pub(crate) mod microedition;

use super::FrameworkClassSpec;

pub(crate) const ALL_CLASS_GROUPS: &[&'static [FrameworkClassSpec]] = &[
    microedition::khronos::egl::CLASSES,
    microedition::khronos::opengles::CLASSES,
];
