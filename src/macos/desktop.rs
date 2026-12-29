use super::*;
use std::{
    io::Read,
    process::{Command, Stdio},
    time::Duration,
};

#[link(name = "ServiceManagement", kind = "framework")]
extern "C" {
    #[link_name = "OBJC_CLASS_$_SMAppService"]
    static SM_APP: u8;
}

pub(super) unsafe fn preference(key: &str) -> String {
    let defaults = msg!(class("NSUserDefaults"), "standardUserDefaults");
    string(msg!(defaults,"stringForKey:",Id=>ns(key)))
}
pub(super) unsafe fn store(key: &str, value: &str) -> bool {
    let defaults = msg!(class("NSUserDefaults"), "standardUserDefaults");
    msg!(defaults,"setObject:forKey:",Id=>ns(value),Id=>ns(key); ());
    msg!(defaults,"synchronize";i8) != 0
}
pub(super) fn journal(raw: &str) -> bool {
    unsafe { store("hid.pending", raw) }
}

pub(super) unsafe fn recover() {
    let raw = preference("hid.pending");
    if raw.is_empty() {
        if preference("recovery.paused") == "1" {
            APP.with_borrow_mut(|app| {
                app.recovery = Some(
                    "Đang tạm dừng sau lần thoát bất thường. Kiểm tra các phím trước khi tiếp tục.",
                )
            });
        }
        return;
    }
    store("recovery.paused", "1");
    let result = APP.with_borrow_mut(|app| {
        app.remapper.load_journal(&raw)?;
        app.remapper.apply(Default::default(), journal)
    });
    APP.with_borrow_mut(|app|app.recovery=Some(match result {
        Ok(())=>"Đã kiểm tra và khôi phục phím sau lần thoát bất thường. Hãy kiểm tra trước khi bật lại.",
        Err(reason)=>reason,
    }));
}

pub(super) unsafe fn login(action: &str) {
    let service = msg!(addr_of!(SM_APP) as Id, "mainAppService");
    if service.is_null() {
        return send("login", "3");
    }
    if matches!(action, "on" | "off") {
        let method = if action == "on" {
            "registerAndReturnError:"
        } else {
            "unregisterAndReturnError:"
        };
        let mut err = NIL;
        if msg!(service, method, *mut Id=>&mut err;i8) == 0 {
            send(
                "notice",
                &format!(
                    "Không đổi được tùy chọn đăng nhập. {}",
                    string(msg!(err, "localizedDescription"))
                ),
            );
        }
    }
    send("login", &msg!(service,"status";isize).to_string());
}

pub(super) unsafe fn files(export: bool, json: &str) {
    let panel = if export {
        msg!(class("NSSavePanel"), "savePanel")
    } else {
        msg!(class("NSOpenPanel"), "openPanel")
    };
    let types = msg!(class("NSArray"),"arrayWithObject:",Id=>ns("json"));
    msg!(panel,"setAllowedFileTypes:",Id=>types;());
    if export {
        msg!(panel,"setNameFieldStringValue:",Id=>ns("MacroMacOS.json");());
    }
    if msg!(panel,"runModal";isize) != 1 {
        return;
    }
    let url = msg!(panel, "URL");
    if export {
        let ok = msg!(ns(json),"writeToURL:atomically:encoding:error:",Id=>url,i8=>1,usize=>4,*mut Id=>null_mut();i8)
            != 0;
        send(
            "notice",
            if ok {
                "Đã xuất cấu hình JSON."
            } else {
                "Không ghi được file JSON."
            },
        );
    } else {
        let path = string(msg!(url, "path"));
        let read = std::fs::File::open(path).and_then(|file| {
            let mut text = String::new();
            file.take(1_048_577).read_to_string(&mut text)?;
            Ok(text)
        });
        match read {
            Ok(s) if s.len() <= 1_048_576 => send("import", &s),
            _ => send("notice", "Chọn file JSON UTF-8 tối đa 1 MB."),
        }
    }
}

static FETCHING: AtomicBool = AtomicBool::new(false);

fn shortcut_names() -> Option<String> {
    let mut child = Command::new("/usr/bin/shortcuts")
        .arg("list")
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::null())
        .spawn()
        .ok()?;
    let pipe = child.stdout.take()?;
    let reader = thread::spawn(move || {
        let mut names = String::new();
        pipe.take(1_048_577).read_to_string(&mut names).ok()?;
        (names.len() <= 1_048_576).then_some(names)
    });
    if !rules::wait_for(&mut child, &AtomicBool::new(false), Duration::from_secs(15)).ok()? {
        return None;
    }
    reader.join().ok()?
}

extern "C" fn listed(ptr: Id) {
    let names = unsafe { Box::from_raw(ptr.cast::<Option<String>>()) };
    FETCHING.store(false, Ordering::Release);
    match names.as_deref() {
        Some(s) if !s.trim().is_empty() => send("shortcuts", s),
        Some(_) => send("listError", "Chưa có Apple Shortcut trên máy."),
        None => send(
            "listError",
            "Không đọc được Apple Shortcuts. Bạn có thể nhập tên bằng tay.",
        ),
    }
}

pub(super) fn list() {
    if FETCHING.swap(true, Ordering::Acquire) {
        return;
    }
    thread::spawn(|| {
        let result = Box::new(shortcut_names());
        unsafe {
            dispatch_async_f(
                addr_of!(_dispatch_main_q),
                Box::into_raw(result).cast(),
                listed,
            );
        }
    });
}

pub(super) extern "C" fn menu_action(_: Id, _: Id, item: Id) {
    unsafe {
        match msg!(item,"tag";isize) {
            1 => show(),
            2 => send("pause", ""),
            3 => CANCEL.store(true, Ordering::Release),
            4 => {
                show();
                send("settings", "");
            }
            _ => (),
        }
    }
}

pub(super) unsafe fn status_bar(delegate: Id) {
    let bar = msg!(class("NSStatusBar"), "systemStatusBar");
    let item = msg!(bar,"statusItemWithLength:",f64=>-1.);
    msg!(item, "retain");
    let button = msg!(item, "button");
    msg!(button,"setTitle:",Id=>ns("⌘");());
    msg!(button,"setToolTip:",Id=>ns("Macro macOS");());
    let menu = msg!(class("NSMenu"), "new");
    msg!(menu,"setAutoenablesItems:",i8=>0;());
    for (tag, title) in [
        (1, "Mở Macro macOS"),
        (2, "Tạm dừng tất cả"),
        (3, "Dừng chuỗi đang chạy"),
        (4, "Cài đặt và dữ liệu…"),
    ] {
        let entry = msg!(menu,"addItemWithTitle:action:keyEquivalent:",Id=>ns(title),Id=>sel("menuAction:"),Id=>ns(""));
        msg!(entry,"setTarget:",Id=>delegate;());
        msg!(entry,"setTag:",isize=>tag;());
        if tag == 2 {
            APP.with_borrow_mut(|app| app.pause_item = entry);
        }
        if tag == 3 {
            APP.with_borrow_mut(|app| app.stop_item = entry);
            msg!(entry,"setEnabled:",i8=>0;());
        }
    }
    msg!(menu,"addItem:",Id=>msg!(class("NSMenuItem"),"separatorItem");());
    msg!(menu,"addItemWithTitle:action:keyEquivalent:",Id=>ns("Thoát Macro macOS"),Id=>sel("terminate:"),Id=>ns(""));
    msg!(item,"setMenu:",Id=>menu;());
}
pub(super) fn stopping(enabled: bool) {
    let item = APP.with_borrow(|app| app.stop_item);
    unsafe {
        msg!(item,"setEnabled:",i8=>i8::from(enabled);());
    }
}
pub(super) unsafe fn pause_title(paused: bool) {
    if !paused && preference("recovery.paused") == "1" {
        store("recovery.paused", "0");
    }
    let item = APP.with_borrow(|app| app.pause_item);
    msg!(item,"setTitle:",Id=>ns(if paused{"Tiếp tục"}else{"Tạm dừng tất cả"});());
}
