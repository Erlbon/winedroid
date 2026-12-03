use super::surface::ActivityRect;

pub const GUI_NAV_BAR_HEIGHT: u32 = 40;
const GUI_BACK_BUTTON_WIDTH: u32 = 64;
const GUI_BACK_BUTTON_HEIGHT: u32 = 28;

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct GuiNavBarState {
    pub hovered: bool,
    pub pressed: bool,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct GuiNavBarLayout {
    pub bar_rect: ActivityRect,
    pub back_button_rect: ActivityRect,
}

pub fn gui_nav_bar_layout(surface_width: u32, app_height: u32) -> GuiNavBarLayout {
    let bar_rect = ActivityRect {
        x: 0,
        y: app_height,
        width: surface_width,
        height: GUI_NAV_BAR_HEIGHT,
    };
    let button_width = GUI_BACK_BUTTON_WIDTH.min(surface_width);
    let button_height = GUI_BACK_BUTTON_HEIGHT.min(GUI_NAV_BAR_HEIGHT);
    let button_x = surface_width.saturating_sub(button_width) / 2;
    let button_y = app_height.saturating_add(GUI_NAV_BAR_HEIGHT.saturating_sub(button_height) / 2);

    GuiNavBarLayout {
        bar_rect,
        back_button_rect: ActivityRect {
            x: button_x,
            y: button_y,
            width: button_width,
            height: button_height,
        },
    }
}

pub fn hit_test_gui_nav_bar_back(point: (f64, f64), surface_width: u32, app_height: u32) -> bool {
    if point.0 < 0.0 || point.1 < 0.0 {
        return false;
    }
    let layout = gui_nav_bar_layout(surface_width, app_height);
    let rect = layout.back_button_rect;
    point.0 >= f64::from(rect.x)
        && point.0 < f64::from(rect.x.saturating_add(rect.width))
        && point.1 >= f64::from(rect.y)
        && point.1 < f64::from(rect.y.saturating_add(rect.height))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn centers_back_button_below_app_surface() {
        let layout = gui_nav_bar_layout(420, 760);
        assert_eq!(layout.bar_rect.x, 0);
        assert_eq!(layout.bar_rect.y, 760);
        assert_eq!(layout.bar_rect.width, 420);
        assert_eq!(layout.bar_rect.height, GUI_NAV_BAR_HEIGHT);
        assert_eq!(layout.back_button_rect.x, 178);
        assert_eq!(layout.back_button_rect.y, 766);
        assert_eq!(layout.back_button_rect.width, 64);
        assert_eq!(layout.back_button_rect.height, 28);
    }

    #[test]
    fn hit_tests_back_button_rect_precisely() {
        assert!(hit_test_gui_nav_bar_back((210.0, 780.0), 420, 760));
        assert!(!hit_test_gui_nav_bar_back((210.0, 759.0), 420, 760));
        assert!(!hit_test_gui_nav_bar_back((10.0, 780.0), 420, 760));
        assert!(!hit_test_gui_nav_bar_back((410.0, 780.0), 420, 760));
    }
}
