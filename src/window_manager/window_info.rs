use core_foundation::array::CFArray;
use core_foundation::base::{CFRelease, CFType, TCFType};
use core_foundation::dictionary::CFDictionary;
use core_foundation::number::CFNumber;
use core_foundation::string::CFString;
use core_graphics::display::CGRect;
use core_graphics::geometry::{CGPoint, CGSize};
use std::ffi::c_void;

#[link(name = "CoreGraphics", kind = "framework")]
extern "C" {
    fn CGWindowListCopyWindowInfo(option: u32, relative_to_window: u32) -> *const c_void;
}

// Window list options
const CG_WINDOW_LIST_OPTION_ON_SCREEN_ONLY: u32 = 1 << 0;
const CG_WINDOW_LIST_EXCLUDE_DESKTOP_ELEMENTS: u32 = 1 << 4;
const CG_NULL_WINDOW_ID: u32 = 0;

#[derive(Debug, Clone)]
pub struct WindowInfo {
    pub id: u32,
    pub pid: i32,
    pub title: String,
    pub bundle_id: Option<String>,
    pub bounds: CGRect,
}

pub fn enumerate_windows() -> Result<Vec<WindowInfo>, String> {
    unsafe {
        let options = CG_WINDOW_LIST_OPTION_ON_SCREEN_ONLY | CG_WINDOW_LIST_EXCLUDE_DESKTOP_ELEMENTS;
        let window_list_info_ptr = CGWindowListCopyWindowInfo(options, CG_NULL_WINDOW_ID);

        if window_list_info_ptr.is_null() {
            return Err("Failed to get window list".to_string());
        }

        let window_array: CFArray<CFDictionary> = CFArray::wrap_under_create_rule(window_list_info_ptr as *const _);
        let mut windows = Vec::new();

        for i in 0..window_array.len() {
            let window_dict = window_array.get(i).unwrap();

            // Check window layer (0 = normal windows)
            let layer_key = CFString::new("kCGWindowLayer");
            if let Some(layer_value) = window_dict.find(layer_key.as_CFTypeRef() as *const c_void) {
                let layer_num = CFType::wrap_under_get_rule(*layer_value).downcast::<CFNumber>();
                if let Some(num) = layer_num {
                    if num.to_i64().unwrap_or(-1) != 0 {
                        continue;
                    }
                }
            }

            // Extract window ID
            let id_key = CFString::new("kCGWindowNumber");
            let id = match window_dict.find(id_key.as_CFTypeRef() as *const c_void) {
                Some(id_ref) => {
                    let id_cf = CFType::wrap_under_get_rule(*id_ref).downcast::<CFNumber>();
                    id_cf.map(|n| n.to_i64().unwrap_or(0) as u32).unwrap_or(0)
                }
                None => continue,
            };

            // Extract PID
            let pid_key = CFString::new("kCGWindowOwnerPID");
            let pid = match window_dict.find(pid_key.as_CFTypeRef() as *const c_void) {
                Some(pid_ref) => {
                    let pid_cf = CFType::wrap_under_get_rule(*pid_ref).downcast::<CFNumber>();
                    pid_cf.map(|n| n.to_i64().unwrap_or(0) as i32).unwrap_or(0)
                }
                None => continue,
            };

            // Extract window title
            let title_key = CFString::new("kCGWindowName");
            let title = match window_dict.find(title_key.as_CFTypeRef() as *const c_void) {
                Some(title_ref) => {
                    let title_cf = CFType::wrap_under_get_rule(*title_ref).downcast::<CFString>();
                    title_cf.map(|s| s.to_string()).unwrap_or_default()
                }
                None => String::new(),
            };

            // Extract window bounds
            let bounds_key = CFString::new("kCGWindowBounds");
            let bounds = match window_dict.find(bounds_key.as_CFTypeRef() as *const c_void) {
                Some(bounds_ref) => {
                    let bounds_cf = CFType::wrap_under_get_rule(*bounds_ref).downcast::<CFDictionary>();
                    bounds_cf.map(|d| parse_cgrect_from_dict(&d)).unwrap_or_else(|| {
                        CGRect::new(&CGPoint::new(0.0, 0.0), &CGSize::new(0.0, 0.0))
                    })
                }
                None => continue,
            };

            // Get bundle ID for the application
            let bundle_id = get_bundle_id_for_pid(pid);

            windows.push(WindowInfo {
                id,
                pid,
                title,
                bundle_id,
                bounds,
            });
        }

        Ok(windows)
    }
}

fn parse_cgrect_from_dict(dict: &CFDictionary) -> CGRect {
    unsafe {
        let x = dict
            .find(CFString::new("X").as_CFTypeRef() as *const c_void)
            .and_then(|v| {
                CFType::wrap_under_get_rule(*v).downcast::<CFNumber>()
                    .map(|n| n.to_f64().unwrap_or(0.0))
            })
            .unwrap_or(0.0);

        let y = dict
            .find(CFString::new("Y").as_CFTypeRef() as *const c_void)
            .and_then(|v| {
                CFType::wrap_under_get_rule(*v).downcast::<CFNumber>()
                    .map(|n| n.to_f64().unwrap_or(0.0))
            })
            .unwrap_or(0.0);

        let width = dict
            .find(CFString::new("Width").as_CFTypeRef() as *const c_void)
            .and_then(|v| {
                CFType::wrap_under_get_rule(*v).downcast::<CFNumber>()
                    .map(|n| n.to_f64().unwrap_or(0.0))
            })
            .unwrap_or(0.0);

        let height = dict
            .find(CFString::new("Height").as_CFTypeRef() as *const c_void)
            .and_then(|v| {
                CFType::wrap_under_get_rule(*v).downcast::<CFNumber>()
                    .map(|n| n.to_f64().unwrap_or(0.0))
            })
            .unwrap_or(0.0);

        CGRect::new(&CGPoint::new(x, y), &CGSize::new(width, height))
    }
}

fn get_bundle_id_for_pid(pid: i32) -> Option<String> {
    use cocoa::appkit::NSRunningApplication;
    use cocoa::base::{id, nil};
    use cocoa::foundation::NSString;
    use objc::{class, msg_send, sel, sel_impl};

    unsafe {
        let app: id = msg_send![class!(NSRunningApplication), runningApplicationWithProcessIdentifier: pid];

        if app == nil {
            return None;
        }

        let bundle_id: id = msg_send![app, bundleIdentifier];

        if bundle_id == nil {
            return None;
        }

        let bundle_id_str = NSString::UTF8String(bundle_id);
        if bundle_id_str.is_null() {
            return None;
        }

        Some(std::ffi::CStr::from_ptr(bundle_id_str).to_string_lossy().into_owned())
    }
}
