pub(crate) mod content;
pub(crate) mod database;
pub(crate) mod graphics;
pub(crate) mod net;
pub(crate) mod text;
pub(crate) mod view;
pub(crate) mod widget;

use super::FrameworkClassSpec;

pub(crate) const ALL_CLASS_GROUPS: &[&'static [FrameworkClassSpec]] = &[
    content::content_values::CLASSES,
    content::shared_preferences::CLASSES,
    database::cursor::CLASSES,
    database::observable::CLASSES,
    database::sql_exception::CLASSES,
    database::sqlite::CLASSES,
    graphics::bitmap::CLASSES,
    graphics::blend_mode::CLASSES,
    graphics::canvas::CLASSES,
    graphics::color::CLASSES,
    graphics::color_filter::CLASSES,
    graphics::color_space::CLASSES,
    graphics::drawable::CLASSES,
    graphics::insets::CLASSES,
    graphics::line_break_config::CLASSES,
    graphics::matrix::CLASSES,
    graphics::outline::CLASSES,
    graphics::paint::CLASSES,
    graphics::path::CLASSES,
    graphics::point::CLASSES,
    graphics::rect::CLASSES,
    graphics::rectf::CLASSES,
    graphics::region::CLASSES,
    graphics::render_node::CLASSES,
    graphics::typeface::CLASSES,
    net::connectivity_manager::CLASSES,
    net::uri::CLASSES,
    text::spanned::CLASSES,
    text::spannable_string::CLASSES,
    text::text_paint::CLASSES,
    text::html::CLASSES,
    text::text_utils::CLASSES,
    text::text_direction::CLASSES,
    text::style::CLASSES,
    text::method::CLASSES,
    text::layout::CLASSES,
    text::boring_layout::CLASSES,
    text::static_layout::CLASSES,
    view::view_tree_observer::CLASSES,
    widget::text_view::CLASSES,
    widget::edit_text::CLASSES,
    widget::image_view::CLASSES,
    widget::image_button::CLASSES,
];
