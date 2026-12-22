//! MuJoCo's built-in user interface: sections of items that show and edit values.
//!
//! [`MjUi`] draws its items to an auxiliary buffer of a [`MjrContext`], and [`MjUi::render`] copies
//! the image to the current framebuffer. An item that edits a value borrows the value as a
//! [`Cell`], so the program can read and write it between the calls.
//!
//! The order of the calls is:
//!
//! 1. Create the interface with [`MjUi::new`] and add the items with [`MjUi::add`].
//! 2. Call [`MjUi::resize`], then create the auxiliary buffer with [`MjrContext::add_aux`] from
//!    [`MjUi::width`], [`MjUi::max_height`] and the `samples` of the [`MjUiThemeSpacing`].
//! 3. Set the rectangle of the interface in [`MjUiState`] and call [`MjUi::update`].
//! 4. Pass each input event to [`MjUi::event`], and call [`MjUi::render`] once per frame.
use std::fmt::{Debug, Formatter, Result as FmtResult};
use std::ffi::{c_char, c_int, c_void};
use std::marker::PhantomData;
use std::cell::Cell;
use std::ptr;

use crate::util::{checked_c_len, write_ascii_to_buf};
use crate::mujoco_c::*;

use super::mj_primitive::{MjtByte, MjtNum};
use super::mj_rendering::MjrContext;

/// Number of built-in spacing themes.
const NTHEME_SPACING: usize = 2;

/// Number of built-in color themes.
const NTHEME_COLOR: usize = 4;

/// Largest key code that [`MjUiDef::with_shortcut`] accepts.
const MAX_KEY: i32 = 999;

/// Mouse and keyboard state that [`MjUi`] reads. The rectangle at index 0 is the entire window.
pub type MjUiState = mjuiState;

impl Default for MjUiState {
    /// Returns a state without rectangles, buttons, keys and events.
    fn default() -> Self {
        Self {
            nrect: 0, rect: [mjrRect { left: 0, bottom: 0, width: 0, height: 0 }; mjMAXUIRECT as usize],
            userdata: ptr::null_mut(), type_: mjtEvent::mjEVENT_NONE as i32,
            left: 0, right: 0, middle: 0, doubleclick: 0, button: 0, buttontime: 0.0,
            x: 0.0, y: 0.0, dx: 0.0, dy: 0.0, sx: 0.0, sy: 0.0,
            control: 0, shift: 0, alt: 0, key: 0, keytime: 0.0,
            mouserect: 0, dragrect: 0, dragbutton: 0, dropcount: 0, droppaths: ptr::null_mut(),
        }
    }
}

/// Spacing theme of a [`MjUi`], in pixels.
pub type MjUiThemeSpacing = mjuiThemeSpacing;

impl MjUiThemeSpacing {
    /// Returns the built-in spacing theme `index`: 0 is tight and 1 is wide.
    /// Wraps [`mjui_themeSpacing`].
    ///
    /// # Panics
    /// Panics if `index >= 2`.
    pub fn builtin(index: usize) -> Self {
        assert!(index < NTHEME_SPACING, "spacing theme {index} is out of range [0, {NTHEME_SPACING})");
        // SAFETY: the index is in range.
        unsafe { mjui_themeSpacing(index as c_int) }
    }
}

/// Color theme of a [`MjUi`].
pub type MjUiThemeColor = mjuiThemeColor;

impl MjUiThemeColor {
    /// Returns the built-in color theme `index`. Wraps [`mjui_themeColor`].
    ///
    /// # Panics
    /// Panics if `index >= 4`.
    pub fn builtin(index: usize) -> Self {
        assert!(index < NTHEME_COLOR, "color theme {index} is out of range [0, {NTHEME_COLOR})");
        // SAFETY: the index is in range.
        unsafe { mjui_themeColor(index as c_int) }
    }
}

/// Mouse button of a [`MjUiState`].
pub type MjtButton = mjtButton;

/// Event type of a [`MjUiState`].
pub type MjtEvent = mjtEvent;

/// Item type of a [`MjUi`].
pub type MjtItem = mjtItem;

/// Section state of a [`MjUi`].
pub type MjtSection = mjtSection;

/// Modifier key of a shortcut.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MjUiModifier {
    /// No modifier key.
    None,
    /// The control key.
    Control,
    /// The shift key.
    Shift,
    /// The alt key.
    Alt,
}

/// Text that an item of a [`MjUi`] edits. It holds at most 299 ASCII characters.
pub struct MjUiText(Cell<[c_char; mjMAXUITEXT as usize]>);

impl MjUiText {
    /// Creates a text.
    ///
    /// # Panics
    /// Panics if [`MjUiText::set`] panics.
    pub fn new(text: &str) -> Self {
        let result = Self::default();
        result.set(text);
        result
    }

    /// Returns the text.
    pub fn get(&self) -> String {
        self.0.get().iter().take_while(|&&c| c != 0).map(|&c| c as u8 as char).collect()
    }

    /// Replaces the text.
    ///
    /// # Panics
    /// Panics if `text` has more than 299 characters, or a character that is not ASCII, NUL or DEL.
    pub fn set(&self, text: &str) {
        let mut buffer = [0; _];
        write_text(&mut buffer, text);
        self.0.set(buffer);
    }
}

impl Default for MjUiText {
    fn default() -> Self {
        Self(Cell::new([0; _]))
    }
}

impl Debug for MjUiText {
    fn fmt(&self, f: &mut Formatter<'_>) -> FmtResult {
        f.debug_tuple("MjUiText").field(&self.get()).finish()
    }
}

/// Value of a radio or select item, and its exclusive upper bound.
#[derive(Debug, Clone, Copy)]
struct Choice<'a> {
    value: &'a Cell<i32>,
    len: usize,
}

impl Choice<'_> {
    /// C uses the value as an unchecked index into the option names.
    fn check(self) {
        let value = self.value.get();
        assert!(
            usize::try_from(value).is_ok_and(|value| value < self.len),
            "the selected option {value} is out of range [0, {})", self.len
        );
    }
}

/// Definition of a section or an item of a [`MjUi`].
///
/// Each constructor panics if the name has more than 39 characters, or a character that is not
/// ASCII, NUL or DEL.
#[derive(Debug, Clone)]
pub struct MjUiDef<'a> {
    ffi: mjuiDef,
    choice: Option<Choice<'a>>,
    /// The definition points to the value that it edits.
    value: PhantomData<&'a Cell<()>>,
}

impl<'a> MjUiDef<'a> {
    fn new<T: ?Sized>(item: MjtItem, name: &str, value: Option<&'a T>, other: &str) -> Self {
        let mut ffi = mjuiDef {
            type_: item as c_int, name: [0; _], state: 1,
            pdata: value.map_or(ptr::null_mut(), |value| ptr::from_ref(value).cast_mut().cast()),
            other: [0; _], otherint: 0,
        };
        write_text(&mut ffi.name, name);
        write_text(&mut ffi.other, other);
        Self { ffi, choice: None, value: PhantomData }
    }

    fn without_value(item: MjtItem, name: &str, other: &str) -> Self {
        Self::new::<()>(item, name, None, other)
    }

    /// Defines a section. The items that follow belong to it.
    pub fn section(name: &str, state: MjtSection) -> Self {
        let mut definition = Self::without_value(MjtItem::mjITEM_SECTION, name, "");
        definition.ffi.state = state as c_int;
        definition
    }

    /// Defines a separator, which is a title between items.
    pub fn separator(name: &str) -> Self {
        Self::without_value(MjtItem::mjITEM_SEPARATOR, name, "")
    }

    /// Defines a separator that opens and closes the items below it.
    pub fn collapsible_separator(name: &str, is_open: bool) -> Self {
        let mut definition = Self::separator(name);
        definition.ffi.state = mjSEPCLOSED as c_int + c_int::from(is_open);
        definition
    }

    /// Defines a static text with a list of `lines`.
    ///
    /// # Panics
    /// Panics if `lines` has more than 35 elements, or if a line is empty or has more than 39
    /// characters.
    pub fn text(name: &str, lines: &[&str]) -> Self {
        Self::without_value(MjtItem::mjITEM_STATIC, name, &join_names(lines))
    }

    /// Defines a button.
    pub fn button(name: &str) -> Self {
        Self::without_value(MjtItem::mjITEM_BUTTON, name, "")
    }

    /// Defines a check box for an integer.
    pub fn check_int(name: &str, value: &'a Cell<i32>) -> Self {
        Self::new(MjtItem::mjITEM_CHECKINT, name, Some(value), "")
    }

    /// Defines a check box for a byte.
    pub fn check_byte(name: &str, value: &'a Cell<MjtByte>) -> Self {
        Self::new(MjtItem::mjITEM_CHECKBYTE, name, Some(value), "")
    }

    /// Defines a group of radio buttons. `value` is the index of the selected option.
    ///
    /// # Panics
    /// Panics if `options` is empty or has more than 35 elements, or if an option is empty or has
    /// more than 39 characters.
    pub fn radio(name: &str, value: &'a Cell<i32>, options: &[&str]) -> Self {
        Self::choice(MjtItem::mjITEM_RADIO, name, value, options)
    }

    /// Defines a group of radio buttons on a single line. `value` is the index of the selected
    /// option.
    ///
    /// # Panics
    /// Panics in the same cases as [`MjUiDef::radio`].
    pub fn radio_line(name: &str, value: &'a Cell<i32>, options: &[&str]) -> Self {
        Self::choice(MjtItem::mjITEM_RADIOLINE, name, value, options)
    }

    /// Defines a selection box. `value` is the index of the selected option.
    ///
    /// # Panics
    /// Panics in the same cases as [`MjUiDef::radio`].
    pub fn select(name: &str, value: &'a Cell<i32>, options: &[&str]) -> Self {
        Self::choice(MjtItem::mjITEM_SELECT, name, value, options)
    }

    fn choice(item: MjtItem, name: &str, value: &'a Cell<i32>, options: &[&str]) -> Self {
        assert!(!options.is_empty(), "options must not be empty");
        let mut definition = Self::new(item, name, Some(value), &join_names(options));
        definition.choice = Some(Choice { value, len: options.len() });
        definition
    }

    /// Defines a slider for an integer.
    ///
    /// # Panics
    /// Panics if the start of `range` is not below its end.
    pub fn slider_int(name: &str, value: &'a Cell<i32>, range: [i32; 2]) -> Self {
        Self::slider(MjtItem::mjITEM_SLIDERINT, name, value, range.map(f64::from))
    }

    /// Defines a slider for a number.
    ///
    /// # Panics
    /// Panics if `range` is not finite or its start is not below its end.
    pub fn slider_num(name: &str, value: &'a Cell<MjtNum>, range: [f64; 2]) -> Self {
        Self::slider(MjtItem::mjITEM_SLIDERNUM, name, value, range)
    }

    fn slider<T>(item: MjtItem, name: &str, value: &'a Cell<T>, range: [f64; 2]) -> Self {
        assert!(range[0] < range[1], "the slider range must not be empty");
        Self::new(item, name, Some(value), &join_ranges(&[range]))
    }

    /// Defines a text field for a list of integers. `ranges` holds one range per value, or is
    /// empty for values without limits.
    ///
    /// # Panics
    /// - When `values` is empty or has more than 7 elements.
    /// - When `ranges` is not empty and its length differs from the length of `values`.
    /// - When a range is not finite, or the text form of all ranges has more than 297 characters.
    pub fn edit_int(name: &str, values: &'a [Cell<i32>], ranges: &[[f64; 2]]) -> Self {
        Self::edit(MjtItem::mjITEM_EDITINT, name, values, ranges)
    }

    /// Defines a text field for a list of numbers. `ranges` holds one range per value, or is
    /// empty for values without limits.
    ///
    /// # Panics
    /// Panics in the same cases as [`MjUiDef::edit_int`].
    pub fn edit_num(name: &str, values: &'a [Cell<MjtNum>], ranges: &[[f64; 2]]) -> Self {
        Self::edit(MjtItem::mjITEM_EDITNUM, name, values, ranges)
    }

    /// Defines a text field for a list of single-precision numbers. `ranges` holds one range per
    /// value, or is empty for values without limits.
    ///
    /// # Panics
    /// Panics in the same cases as [`MjUiDef::edit_int`].
    pub fn edit_float(name: &str, values: &'a [Cell<f32>], ranges: &[[f64; 2]]) -> Self {
        Self::edit(MjtItem::mjITEM_EDITFLOAT, name, values, ranges)
    }

    fn edit<T>(item: MjtItem, name: &str, values: &'a [Cell<T>], ranges: &[[f64; 2]]) -> Self {
        assert!(
            (1..=mjMAXUIEDIT as usize).contains(&values.len()),
            "an edit item must have 1 to {mjMAXUIEDIT} values, got {}", values.len()
        );
        assert!(ranges.is_empty() || ranges.len() == values.len(), "ranges must have one element per value");
        Self::new(item, name, Some(values), &format!("{} {}", values.len(), join_ranges(ranges)))
    }

    /// Defines a field for a text.
    pub fn edit_text(name: &str, value: &'a MjUiText) -> Self {
        Self::new(MjtItem::mjITEM_EDITTXT, name, Some(value), "")
    }

    /// Builder method for setting the shortcut of a section, a button or a check box. `key` is a
    /// GLFW key code, e.g. [`mjKEY_F1`] or an uppercase ASCII letter.
    ///
    /// # Panics
    /// - When the definition is not a section, a button or a check box.
    /// - When `key` is not in `[1, 999]`.
    pub fn with_shortcut(mut self, modifier: MjUiModifier, key: i32) -> Self {
        const TYPES: [i32; 4] = [
            MjtItem::mjITEM_SECTION as i32, MjtItem::mjITEM_BUTTON as i32,
            MjtItem::mjITEM_CHECKINT as i32, MjtItem::mjITEM_CHECKBYTE as i32,
        ];
        assert!(TYPES.contains(&self.ffi.type_), "this type of item has no shortcut");
        assert!((1..=MAX_KEY).contains(&key), "key {key} is out of range [1, {MAX_KEY}]");
        let modifier = match modifier {
            MjUiModifier::None => ' ',
            MjUiModifier::Control => 'C',
            MjUiModifier::Shift => 'S',
            MjUiModifier::Alt => 'A',
        };
        write_text(&mut self.ffi.other, &format!("{modifier}#{key}"));
        self
    }

    /// Builder method for showing a check box in the title of a section.
    ///
    /// # Panics
    /// Panics if the definition is not a section.
    pub fn with_title_checkbox(mut self, is_checked: bool) -> Self {
        assert!(self.is_section(), "only a section has a title check box");
        self.ffi.otherint = 1 + c_int::from(is_checked);
        self
    }

    /// Builder method for setting the id that [`MjUi::event`] returns with the item.
    ///
    /// # Panics
    /// Panics if the definition is a section.
    pub fn with_user_id(mut self, user_id: i32) -> Self {
        assert!(!self.is_section(), "a section has no user id");
        self.ffi.otherint = user_id;
        self
    }

    /// Builder method for disabling the item.
    ///
    /// # Panics
    /// Panics if the definition is a section or a separator.
    pub fn with_disabled(self) -> Self {
        self.with_state(0)
    }

    /// Builder method for setting the category that the predicate of
    /// [`MjUi::set_predicate`] receives for the item.
    ///
    /// # Panics
    /// - When the definition is a section or a separator.
    /// - When `category` is below 2.
    pub fn with_category(self, category: i32) -> Self {
        assert!(category >= 2, "category must be at least 2, got {category}");
        self.with_state(category)
    }

    fn with_state(mut self, state: c_int) -> Self {
        assert!(
            !self.is_section() && self.ffi.type_ != MjtItem::mjITEM_SEPARATOR as c_int,
            "a section or a separator is always enabled"
        );
        self.ffi.state = state;
        self
    }

    fn is_section(&self) -> bool {
        self.ffi.type_ == MjtItem::mjITEM_SECTION as c_int
    }
}

/// Position of an item in a [`MjUi`] and its user id.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct MjUiItemId {
    /// Index of the section.
    pub section: usize,
    /// Index of the item in the section.
    pub item: usize,
    /// Id set with [`MjUiDef::with_user_id`].
    pub user_id: i32,
}

/// Data that the predicate callback reads.
struct Context<'a> {
    predicate: Option<Box<dyn Fn(i32) -> bool + 'a>>,
    choices: Vec<Choice<'a>>,
}

/// User interface that shows and edits values of the program.
///
/// Every method that takes a [`MjrContext`] needs the OpenGL context of that [`MjrContext`] to be
/// current.
pub struct MjUi<'a> {
    ffi: Box<mjUI>,
    context: Box<Context<'a>>,
}

impl<'a> MjUi<'a> {
    /// Creates an interface without sections, with the built-in themes 0.
    ///
    /// `rectangle_id` is the index of its rectangle in [`MjUiState`], and `aux_id` is the index of
    /// its auxiliary buffer in the [`MjrContext`].
    ///
    /// # Panics
    /// - When `rectangle_id` is not in `[1, 25)`.
    /// - When `aux_id >= 10`.
    pub fn new(rectangle_id: usize, aux_id: usize) -> Self {
        assert!(
            (1..mjMAXUIRECT as usize).contains(&rectangle_id),
            "rectangle {rectangle_id} is out of range [1, {mjMAXUIRECT})"
        );
        assert!(aux_id < mjNAUX as usize, "auxiliary buffer {aux_id} is out of range [0, {mjNAUX})");
        // SAFETY: mjUI holds only numbers, nullable pointers and a nullable callback, so an
        // all-zero value is valid. MuJoCo starts from the same value.
        let mut ffi = unsafe { Box::<mjUI>::new_zeroed().assume_init() };
        ffi.spacing = MjUiThemeSpacing::builtin(0);
        ffi.color = MjUiThemeColor::builtin(0);
        ffi.rectid = rectangle_id as c_int;
        ffi.auxid = aux_id as c_int;
        Self { ffi, context: Box::new(Context { predicate: None, choices: Vec::new() }) }
    }

    /// Returns the spacing theme.
    pub fn spacing(&self) -> &MjUiThemeSpacing {
        &self.ffi.spacing
    }

    /// Sets the spacing theme. Call [`MjUi::resize`] afterwards.
    pub fn set_spacing(&mut self, spacing: MjUiThemeSpacing) {
        self.ffi.spacing = spacing;
    }

    /// Returns the color theme.
    pub fn color(&self) -> &MjUiThemeColor {
        &self.ffi.color
    }

    /// Sets the color theme. Call [`MjUi::update`] afterwards.
    pub fn set_color(&mut self, color: MjUiThemeColor) {
        self.ffi.color = color;
    }

    /// Sets the function that enables or disables the items with a category (see
    /// [`MjUiDef::with_category`]). Without a predicate these items are enabled.
    ///
    /// # Note
    /// The process ends when `predicate` panics, or when it changes the value of a radio or select
    /// item to a value that is not the index of an option.
    pub fn set_predicate(&mut self, predicate: impl Fn(i32) -> bool + 'a) {
        self.context.predicate = Some(Box::new(predicate));
        self.ffi.predicate = Some(call_predicate);
    }

    /// Adds sections and items. An item belongs to the last section before it.
    /// Wraps [`mjui_add`].
    ///
    /// # Panics
    /// - When an item has no section before it.
    /// - When the interface gets more than 10 sections, or a section more than 200 items.
    pub fn add(&mut self, definitions: impl IntoIterator<Item = MjUiDef<'a>>) {
        let definitions = definitions.into_iter().collect::<Vec<_>>();
        let mut nsect = self.nsection();
        let mut nitem = nsect.checked_sub(1).map_or(0, |last| self.nitem(last));
        for definition in &definitions {
            // MuJoCo ends the process in each of these cases.
            if definition.is_section() {
                assert!(nsect < mjMAXUISECT as usize, "too many sections");
                (nsect, nitem) = (nsect + 1, 0);
            } else {
                assert_ne!(nsect, 0, "an item needs a section before it");
                assert!(nitem < mjMAXUIITEM as usize, "too many items in a section");
                nitem += 1;
            }
        }
        let table = self.register(definitions);
        // SAFETY: the table ends with mjITEM_END, fits in the interface, and points to values that
        // outlive the interface.
        unsafe { mjui_add(&mut *self.ffi, table.as_ptr()) };
    }

    /// Adds items to the end of `section`. Wraps [`mjui_addToSection`].
    ///
    /// # Panics
    /// - When `section >= nsection`.
    /// - When `definitions` holds a section.
    /// - When the section gets more than 200 items.
    pub fn add_to_section(&mut self, section: usize, definitions: impl IntoIterator<Item = MjUiDef<'a>>) {
        let definitions = definitions.into_iter().collect::<Vec<_>>();
        assert!(!definitions.iter().any(MjUiDef::is_section), "a section cannot hold a section");
        assert!(self.nitem(section) + definitions.len() <= mjMAXUIITEM as usize, "too many items in a section");
        let table = self.register(definitions);
        // SAFETY: as in `add`; the section exists.
        unsafe { mjui_addToSection(&mut *self.ffi, section as c_int, table.as_ptr()) };
    }

    /// Keeps the choices of `definitions` and returns the table that MuJoCo reads.
    fn register(&mut self, definitions: Vec<MjUiDef<'a>>) -> Vec<mjuiDef> {
        self.context.choices.extend(definitions.iter().filter_map(|definition| definition.choice));
        let end = MjUiDef::without_value(MjtItem::mjITEM_END, "", "");
        definitions.into_iter().chain([end]).map(|definition| definition.ffi).collect()
    }

    /// Returns the number of sections.
    pub fn nsection(&self) -> usize {
        self.ffi.nsect as usize
    }

    /// Returns the number of items in `section`.
    ///
    /// # Panics
    /// Panics if `section >= nsection`.
    pub fn nitem(&self, section: usize) -> usize {
        assert!(section < self.nsection(), "section {section} is out of range [0, {})", self.nsection());
        self.ffi.sect[section].nitem as usize
    }

    /// Reports whether the check box in the title of `section` is checked.
    ///
    /// # Panics
    /// Panics if `section >= nsection`.
    pub fn is_section_checked(&self, section: usize) -> bool {
        assert!(section < self.nsection(), "section {section} is out of range [0, {})", self.nsection());
        self.ffi.sect[section].checkbox == 2
    }

    /// Returns the width in pixels, which [`MjUi::resize`] computes.
    pub fn width(&self) -> u32 {
        self.ffi.width as u32
    }

    /// Returns the height in pixels with the current state of the sections.
    pub fn height(&self) -> u32 {
        self.ffi.height as u32
    }

    /// Returns the height in pixels when all sections are open.
    pub fn max_height(&self) -> u32 {
        self.ffi.maxheight as u32
    }

    /// Computes the sizes of the interface. Wraps [`mjui_resize`].
    ///
    /// Call this after a change of the items, of the spacing theme or of the font.
    pub fn resize(&mut self, context: &MjrContext) {
        // SAFETY: the interface and the context are valid.
        unsafe { mjui_resize(&mut *self.ffi, context.ffi()) };
    }

    /// Draws items to the auxiliary buffer. Wraps [`mjui_update`].
    ///
    /// [`None`] as `section` selects all sections, and [`None`] as `item` selects all items.
    ///
    /// # Panics
    /// - When `context` has no auxiliary buffer for the interface (see [`MjrContext::add_aux`]).
    /// - When the value of a radio or select item is not the index of an option.
    /// - When `section` or `item` is out of range.
    pub fn update(&mut self, section: Option<usize>, item: Option<usize>, state: &MjUiState, context: &MjrContext) {
        if let Some(section) = section {
            let nitem = self.nitem(section);
            assert!(item.is_none_or(|item| item < nitem), "the item is out of range [0, {nitem})");
        }
        self.prepare(context);
        let raw_id = |id: Option<usize>| id.map_or(-1, checked_c_len);
        // SAFETY: the ids are checked above, and `prepare` checked the values and the buffer.
        unsafe { mjui_update(raw_id(section), raw_id(item), &*self.ffi, state, context.ffi()) };
    }

    /// Handles the event in `state`. Returns the item that the event changed, or [`None`].
    /// Wraps [`mjui_event`].
    ///
    /// # Panics
    /// - When `context` has no auxiliary buffer for the interface (see [`MjrContext::add_aux`]).
    /// - When the value of a radio or select item is not the index of an option.
    pub fn event(&mut self, state: &mut MjUiState, context: &MjrContext) -> Option<MjUiItemId> {
        self.prepare(context);
        // SAFETY: `prepare` checked the values and the buffer. A non-null result points to an item
        // of the interface.
        let item = unsafe { mjui_event(&mut *self.ffi, state, context.ffi()).as_ref() }?;
        Some(MjUiItemId { section: item.sectionid as usize, item: item.itemid as usize, user_id: item.userid })
    }

    /// Copies the image of the interface to the current framebuffer. Wraps [`mjui_render`].
    ///
    /// # Panics
    /// - When `context` has no auxiliary buffer for the interface (see [`MjrContext::add_aux`]).
    /// - When the value of a radio or select item is not the index of an option.
    pub fn render(&mut self, state: &MjUiState, context: &MjrContext) {
        self.prepare(context);
        // SAFETY: `prepare` checked the values and the buffer.
        unsafe { mjui_render(&mut *self.ffi, state, context.ffi()) };
    }

    /// Checks what C reads without a check, and passes the context to the predicate.
    fn prepare(&mut self, context: &MjrContext) {
        let aux_id = self.ffi.auxid as usize;
        // MuJoCo ends the process for a missing buffer.
        assert_ne!(context.ffi().auxFBO[aux_id], 0, "auxiliary buffer {aux_id} does not exist");
        self.context.choices.iter().for_each(|choice| choice.check());
        self.ffi.userdata = (&raw const *self.context).cast_mut().cast();
    }

    /// Reference to the wrapped FFI struct.
    pub fn ffi(&self) -> &mjUI {
        &self.ffi
    }

    /// Mutable reference to the wrapped FFI struct.
    ///
    /// # Safety
    /// Modifying the underlying FFI struct directly can break the invariants
    /// upheld by the `mujoco-rs` wrappers and cause undefined behavior.
    pub unsafe fn ffi_mut(&mut self) -> &mut mjUI {
        &mut self.ffi
    }
}

impl Debug for MjUi<'_> {
    fn fmt(&self, f: &mut Formatter<'_>) -> FmtResult {
        f.debug_struct("MjUi")
            .field("nsection", &self.nsection())
            .field("width", &self.width())
            .field("height", &self.height())
            .finish_non_exhaustive()
    }
}

/// Calls the predicate of the [`Context`] at `context`.
unsafe extern "C" fn call_predicate(category: c_int, context: *mut c_void) -> c_int {
    // SAFETY: `MjUi::prepare` passes a context that outlives the call and that nobody mutates.
    let context = unsafe { &*context.cast::<Context<'_>>() };
    let is_enabled = context.predicate.as_ref().is_none_or(|predicate| predicate(category));
    // The predicate can write to the cells, and C reads them after this call.
    context.choices.iter().for_each(|choice| choice.check());
    c_int::from(is_enabled)
}

/// Writes a text that MuJoCo draws to `buffer`.
fn write_text(buffer: &mut [c_char], text: &str) {
    // C indexes its table of 127 character widths with each byte.
    assert!(!text.contains('\x7F'), "the text must not contain DEL");
    write_ascii_to_buf(buffer, text);
}

/// Joins the names of a list the way MuJoCo parses them.
fn join_names(names: &[&str]) -> String {
    assert!(names.len() <= mjMAXUIMULTI as usize, "a list must have at most {mjMAXUIMULTI} names");
    assert!(
        names.iter().all(|name| (1..mjMAXUINAME as usize).contains(&name.len()) && !name.contains('\n')),
        "each name in a list must have 1 to {} characters and no line break", mjMAXUINAME - 1
    );
    names.join("\n")
}

/// Joins ranges the way MuJoCo parses them.
fn join_ranges(ranges: &[[f64; 2]]) -> String {
    let limits = ranges.as_flattened();
    assert!(limits.iter().all(|limit| limit.is_finite()), "each range must be finite");
    limits.iter().map(|limit| format!("{limit:e}")).collect::<Vec<_>>().join(" ")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_themes() {
        assert!(MjUiThemeSpacing::builtin(0).total < MjUiThemeSpacing::builtin(1).total);
        assert_ne!(MjUiThemeColor::builtin(0).master, MjUiThemeColor::builtin(1).master);
    }

    #[test]
    #[should_panic(expected = "color theme 4")]
    fn test_theme_out_of_range() {
        MjUiThemeColor::builtin(4);
    }

    /// Checks what MuJoCo parsed from each definition.
    #[test]
    fn test_add() {
        let (flag, option, number) = (Cell::new(0), Cell::new(0), Cell::new(0.0));
        let numbers = [const { Cell::new(0.0) }; 7];
        let limits = [[-1e300, 0.1 + 0.2]; 7];
        let mut ui = MjUi::new(1, 0);
        ui.add([
            MjUiDef::section("First", MjtSection::mjSECT_OPEN)
                .with_shortcut(MjUiModifier::Alt, b'F'.into()).with_title_checkbox(true),
            MjUiDef::button("Button").with_shortcut(MjUiModifier::Control, mjKEY_F1 as i32).with_user_id(7),
            MjUiDef::select("Select", &option, &["one", "two"]).with_category(3),
            MjUiDef::section("Second", MjtSection::mjSECT_FIXED),
            MjUiDef::slider_num("Slider", &number, [-0.25, 1e30]),
            MjUiDef::edit_num("Edit", &numbers, &limits).with_disabled(),
        ]);
        ui.add_to_section(0, [MjUiDef::check_int("Check", &flag)]);

        assert_eq!((ui.nsection(), ui.nitem(0), ui.nitem(1)), (2, 3, 2));
        assert!(ui.is_section_checked(0) && !ui.is_section_checked(1));
        let [first, second] = ui.ffi().sect.first_chunk().unwrap();
        assert_eq!((first.modifier, first.shortcut), (4, b'F'.into()));

        // SAFETY: each union field is the one that the type of the item uses.
        unsafe {
            let button = first.item[0].__bindgen_anon_1.single.as_ref();
            assert_eq!((button.modifier, button.shortcut, first.item[0].userid), (1, mjKEY_F1 as i32, 7));
            assert_eq!((first.item[1].__bindgen_anon_1.multi.as_ref().nelem, first.item[1].state), (2, 3));
            assert_eq!(second.item[0].__bindgen_anon_1.slider.as_ref().range, [-0.25, 1e30]);
            let edit = second.item[1].__bindgen_anon_1.edit.as_ref();
            assert_eq!((edit.nelem, edit.range, second.item[1].state), (7, limits, 0));
        }
        assert!(ptr::addr_eq(first.item[2].pdata, flag.as_ptr()));
    }

    #[test]
    fn test_limits() {
        let mut ui = MjUi::new(1, 0);
        ui.add([MjUiDef::section("Section", MjtSection::mjSECT_OPEN)]);
        ui.add((0..200).map(|_| MjUiDef::button("Button")));
        assert_eq!(ui.nitem(0), 200);
        ui.add((0..9).map(|_| MjUiDef::section("Section", MjtSection::mjSECT_OPEN)));
        assert_eq!(ui.nsection(), 10);
    }

    #[test]
    #[should_panic(expected = "too many items")]
    fn test_too_many_items() {
        let mut ui = MjUi::new(1, 0);
        ui.add([MjUiDef::section("Section", MjtSection::mjSECT_OPEN)]);
        ui.add_to_section(0, (0..201).map(|_| MjUiDef::button("Button")));
    }

    #[test]
    #[should_panic(expected = "too many sections")]
    fn test_too_many_sections() {
        MjUi::new(1, 0).add((0..11).map(|_| MjUiDef::section("Section", MjtSection::mjSECT_OPEN)));
    }

    #[test]
    #[should_panic(expected = "needs a section")]
    fn test_item_without_section() {
        MjUi::new(1, 0).add([MjUiDef::button("Button")]);
    }

    #[test]
    #[should_panic(expected = "1 to 39 characters")]
    fn test_empty_option() {
        MjUiDef::radio("Radio", &Cell::new(0), &["one", ""]);
    }

    #[test]
    #[should_panic(expected = "1 to 7 values")]
    fn test_too_many_values() {
        MjUiDef::edit_int("Edit", &[const { Cell::new(0) }; 8], &[]);
    }

    #[test]
    fn test_text() {
        let text = MjUiText::new(&"a".repeat(299));
        assert_eq!(text.get().len(), 299);
        text.set("short");
        assert_eq!(text.get(), "short");
    }
}
