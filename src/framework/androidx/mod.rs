pub(crate) mod appcompat;
pub(crate) mod fragment;
pub(crate) mod lifecycle;
pub(crate) mod material;
pub(crate) mod preference;
pub(crate) mod recyclerview;
pub(crate) mod work;

use super::FrameworkClassSpec;

pub(crate) const ALL_CLASS_GROUPS: &[&'static [FrameworkClassSpec]] = &[
    appcompat::CLASSES,
    fragment::CLASSES,
    lifecycle::CLASSES,
    preference::CLASSES,
    work::CLASSES,
    recyclerview::CLASSES,
    material::CLASSES,
];
