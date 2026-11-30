use super::FrameworkClassSpec;

pub(crate) mod json;
pub(crate) mod xml;
pub(crate) mod xmlpull;

pub(crate) const ALL_CLASS_GROUPS: &[&'static [FrameworkClassSpec]] =
    &[json::CLASSES, xml::sax::CLASSES, xmlpull::CLASSES];
