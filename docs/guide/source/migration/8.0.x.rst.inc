.. _migrate_8_0_0:

Migrating to 8.0.0
==================


Constraint update without the cone Hessian flag
-----------------------------------------------

:docs-rs:`~~mujoco_rs::wrappers::mj_data::<struct>MjData::<method>constraint_update`
lost its last parameter, because MuJoCo removed it.

.. code-block:: rust

    // Before
    data.constraint_update(&jar, Some(&mut cost), false).unwrap();

    // After
    data.constraint_update(&jar, Some(&mut cost)).unwrap();


Flex materials are a list
-------------------------

A flex can now have more than one material.
:docs-rs:`~~mujoco_rs::wrappers::mj_editing::<struct>MjsFlex::<method>set_material`
splits its argument on whitespace, and ``with_material`` is removed.

.. code-block:: rust

    // Before
    flex.with_material("cloth");

    // After
    flex.set_material("cloth");
    flex.append_material("lining");


