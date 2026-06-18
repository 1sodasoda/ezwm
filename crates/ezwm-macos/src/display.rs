use objc2_app_kit::NSScreen;
use objc2_core_foundation::CGRect;
use objc2_foundation::MainThreadMarker;
use objc2_foundation::NSNumber;
use objc2_foundation::ns_string;

#[derive(PartialEq)]
pub struct DisplayId(u32);

pub struct Display {
    pub id: DisplayId,
    pub frame: CGRect,
    pub visible_frame: CGRect,
    pub scale_factor: f64,
    pub is_main: bool,
}

pub enum DisplayEvent {
    Added(Display),
    Removed(DisplayId),
    Changed(Display),
}

pub fn get_displays(mtm: &MainThreadMarker) -> Vec<Display> {
    let screens = NSScreen::screens(*mtm);
    screens.iter()
        .map(|screen| {
            let id = get_display_id(&screen);
            let frame = screen.frame();
            let visible_frame = screen.visibleFrame();
            let scale_factor = screen.backingScaleFactor();
            let is_main = NSScreen::mainScreen(*mtm)
                .map(|main| main == screen)
                .unwrap_or(false);
            Display{
                id,
                frame,
                visible_frame,
                scale_factor,
                is_main,
            }
        })
        .collect()
}

pub fn find_display_by_id(id: &DisplayId, mtm: &MainThreadMarker) -> Option<Display> {
    get_displays(&mtm).into_iter()
        .find(|screen| {
            screen.id == *id
        })
}

fn get_display_id(screen: &NSScreen) -> DisplayId {
    DisplayId(
        screen
            .deviceDescription()
            .objectForKey(ns_string!("NSScreenNumber"))
            .unwrap()
            .downcast_ref::<NSNumber>()
            .unwrap()
            .unsignedIntValue()
    )
}
