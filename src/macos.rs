use crate::{
    mapping::Remapper,
    rules::{self, Step},
};
use std::{
    cell::RefCell,
    collections::BTreeMap,
    ffi::{c_char, c_void, CStr, CString},
    mem::transmute,
    ptr::{addr_of, null_mut},
    sync::atomic::{AtomicBool, Ordering},
    thread,
};

type Id = *mut c_void;
const NIL: Id = null_mut();
#[repr(C)]
#[derive(Clone, Copy)]
struct Rect(f64, f64, f64, f64);
#[repr(C)]
struct Size(f64, f64);
#[repr(C)]
#[derive(Default)]
struct Pair(u32, u32);

#[link(name = "objc")]
extern "C" {
    fn objc_getClass(name: *const c_char) -> Id;
    fn objc_allocateClassPair(parent: Id, name: *const c_char, extra: usize) -> Id;
    fn objc_registerClassPair(class: Id);
    fn class_addMethod(class: Id, sel: Id, imp: *const c_void, types: *const c_char) -> i8;
    fn sel_registerName(name: *const c_char) -> Id;
    fn objc_msgSend();
    fn objc_autoreleasePoolPush() -> Id;
    fn objc_autoreleasePoolPop(pool: Id);
}

#[link(name = "AppKit", kind = "framework")]
extern "C" {
    #[link_name = "OBJC_CLASS_$_NSApplication"]
    static OBJC_CLASS_NSApplication: u8;
}
#[link(name = "WebKit", kind = "framework")]
extern "C" {
    #[link_name = "OBJC_CLASS_$_WKWebView"]
    static OBJC_CLASS_WKWebView: u8;
}

#[link(name = "Carbon", kind = "framework")]
extern "C" {
    fn GetEventDispatcherTarget() -> Id;
    fn GetEventKind(event: Id) -> u32;
    fn InstallEventHandler(
        target: Id,
        callback: extern "C" fn(Id, Id, Id) -> i32,
        count: u32,
        events: *const Pair,
        data: Id,
        handler: *mut Id,
    ) -> i32;
    fn GetEventParameter(
        event: Id,
        name: u32,
        kind: u32,
        actual: *mut u32,
        size: u32,
        used: *mut u32,
        out: *mut Pair,
    ) -> i32;
    fn RegisterEventHotKey(
        code: u32,
        mods: u32,
        id: Pair,
        target: Id,
        options: u32,
        out: *mut Id,
    ) -> i32;
    fn UnregisterEventHotKey(key: Id) -> i32;
}

extern "C" {
    static _dispatch_main_q: u8;
    fn dispatch_after_f(when: u64, queue: *const u8, context: Id, handler: extern "C" fn(Id));
    fn dispatch_time(base: u64, delta: i64) -> u64;
    fn dispatch_async_f(queue: *const u8, context: Id, handler: extern "C" fn(Id));
}

// Use fixed C signatures, including the struct arguments, on both macOS ABIs.
unsafe fn class(name: &str) -> Id {
    objc_getClass(CString::new(name).unwrap().as_ptr())
}
unsafe fn sel(name: &str) -> Id {
    sel_registerName(CString::new(name).unwrap().as_ptr())
}
macro_rules! msg {
    ($obj:expr, $name:expr $(, $t:ty => $arg:expr)* ; $ret:ty) => {{
        let send: extern "C" fn(Id,Id $(,$t)*) -> $ret = transmute(objc_msgSend as *const ());
        send($obj,sel($name) $(,$arg)*)
    }};
    ($obj:expr, $name:expr $(, $t:ty => $arg:expr)*) => {
        msg!($obj, $name $(,$t => $arg)*; Id)
    };
}
unsafe fn ns(value: &str) -> Id {
    let text = CString::new(value).unwrap_or_default();
    msg!(class("NSString"), "stringWithUTF8String:", *const c_char => text.as_ptr())
}
unsafe fn string(obj: Id) -> String {
    let bytes = msg!(obj,"UTF8String"; *const c_char);
    if bytes.is_null() {
        return String::new();
    }
    CStr::from_ptr(bytes).to_string_lossy().into_owned()
}

mod desktop;
mod hotkeys;
mod probe;
#[derive(Default)]
struct Session {
    keyboard: hotkeys::Keyboard,
    pause_item: Id,
    stop_item: Id,
    smoke: bool,
    benchmark: bool,
    recovery: Option<&'static str>,
    window: Id,
    view: Id,
    handler_ready: bool,
    keys: Vec<Id>,
    tasks: BTreeMap<u32, Vec<Step>>,
    remapper: Remapper,
}
thread_local! { static APP: RefCell<Session> = RefCell::new(Session::default()); }
static RUNNING: AtomicBool = AtomicBool::new(false);
static CANCEL: AtomicBool = AtomicBool::new(false);
const SIGNATURE: u32 = u32::from_be_bytes(*b"PhNh");

fn send(kind: &str, value: &str) {
    let view = APP.with_borrow(|app| app.view);
    // Never interpolate a name or a path as executable JavaScript.
    let data: String = value
        .encode_utf16()
        .map(|c| format!("\\u{c:04x}"))
        .collect();
    let script = format!(r#"window.receive("{kind}","{data}")"#);
    unsafe {
        msg!(view,"evaluateJavaScript:completionHandler:",Id=>ns(&script),Id=>NIL; ());
    }
}

extern "C" fn completed(ptr: Id) {
    let result = unsafe { Box::from_raw(ptr.cast::<String>()) };
    RUNNING.store(false, Ordering::Release);
    desktop::stopping(false);
    send("done", &result);
    if !result.is_empty() && *result != rules::CANCELLED {
        unsafe {
            show();
        }
    }
}

fn execute(id: u32, steps: Vec<Step>) {
    if RUNNING.swap(true, Ordering::Acquire) {
        return send(
            "notice",
            "Đang chạy một chuỗi thao tác. Hãy chờ chuỗi này kết thúc.",
        );
    }
    CANCEL.store(false, Ordering::Release);
    desktop::stopping(true);
    send("running", &id.to_string());
    thread::spawn(move || {
        let result = Box::new(rules::run(&steps, &CANCEL).err().unwrap_or_default());
        unsafe {
            dispatch_async_f(
                addr_of!(_dispatch_main_q),
                Box::into_raw(result).cast(),
                completed,
            );
        }
    });
}

extern "C" fn pressed(_: Id, event: Id, _: Id) -> i32 {
    let mut key = Pair::default();
    let status = unsafe {
        GetEventParameter(
            event,
            u32::from_be_bytes(*b"----"),
            u32::from_be_bytes(*b"hkid"),
            null_mut(),
            8,
            null_mut(),
            &mut key,
        )
    };
    if status != 0 || key.0 != SIGNATURE {
        return -9874;
    }
    if key.1 == probe::ID && APP.with_borrow(|s| s.benchmark) {
        send("probe", "");
        return 0;
    }
    hotkeys::handle(key.1, unsafe { GetEventKind(event) } == 5);
    0
}

unsafe fn unregister(app: &mut Session, keep_modifier: bool) {
    app.keyboard.reset(keep_modifier);
    for key in app.keys.drain(..) {
        UnregisterEventHotKey(key);
    }
}

unsafe fn apply(state: &str, rows: &str, changing_maps: bool, restoring: bool) {
    let Some(plan) = rules::parse(rows) else {
        return send("error", "Cấu hình phím tắt không hợp lệ.");
    };
    let mut failed = Vec::new();
    let mapping_error = APP.with_borrow_mut(|app| {
        let hyper = plan
            .triggers
            .values()
            .any(|t| *t == crate::gestures::Trigger::Hyper);
        let reserved = hyper && app.handler_ready && app.keyboard.prepare();
        let err = if hyper && !reserved {
            "Không giữ được phím F18 cho Hyper Key. Kiểm tra các ứng dụng khác."
        } else if restoring {
            ""
        } else {
            app.remapper
                .apply(plan.mappings, desktop::journal)
                .err()
                .unwrap_or("")
        };
        if changing_maps && !err.is_empty() {
            if app.keyboard.hyper_bindings.is_empty() {
                app.keyboard.drop_modifier();
            }
            return err;
        }
        unregister(app, reserved && err.is_empty());
        app.keyboard.gestures.triggers = plan.triggers;
        app.tasks = plan.tasks;
        for (id, key, mods) in plan.hotkeys {
            if app.keyboard.gestures.triggers[&id] == crate::gestures::Trigger::Hyper {
                if !err.is_empty() {
                    failed.push(id.to_string());
                    continue;
                }
                app.keyboard.hyper_bindings.push((id, key));
            }
            let mut reference = NIL;
            if !app.handler_ready
                || RegisterEventHotKey(
                    key,
                    mods,
                    Pair(SIGNATURE, id),
                    GetEventDispatcherTarget(),
                    0,
                    &mut reference,
                ) != 0
            {
                failed.push(id.to_string());
            } else {
                app.keys.push(reference);
            }
        }
        err
    });
    if changing_maps && !mapping_error.is_empty() {
        return send("error", mapping_error);
    }
    if !state.is_empty() {
        let old = desktop::preference("rules.v1");
        if !old.is_empty() && old != state && !desktop::store("rules.backup", &old) {
            send("notice", "Không ghi được bản sao trước khi lưu.");
        }
        if !desktop::store("rules.v1", state) {
            send(
                "notice",
                "Cấu hình đã áp dụng nhưng chưa lưu được xuống ổ đĩa.",
            );
        }
    }
    if !restoring {
        send("applied", &format!("{}\t{mapping_error}", failed.join(",")));
    }
}

unsafe fn pick(kind: &str) {
    let panel = msg!(class("NSOpenPanel"), "openPanel");
    msg!(panel,"setCanChooseDirectories:", i8=>i8::from(kind=="folder"); ());
    msg!(panel,"setCanChooseFiles:", i8=>i8::from(kind!="folder"); ());
    if kind == "app" {
        let types = msg!(class("NSArray"),"arrayWithObject:",Id=>ns("app"));
        msg!(panel,"setAllowedFileTypes:",Id=>types; ());
        let dir = msg!(class("NSURL"),"fileURLWithPath:",Id=>ns("/Applications"));
        msg!(panel,"setDirectoryURL:",Id=>dir; ());
    }
    if msg!(panel,"runModal";isize) == 1 {
        send("picked", &string(msg!(msg!(panel, "URL"), "path")));
    }
}

extern "C" fn message(_: Id, _: Id, _: Id, event: Id) {
    unsafe {
        if msg!(msg!(event,"frameInfo"),"isMainFrame"; i8) == 0 {
            return;
        }
        let url = string(msg!(msg!(msg!(event, "webView"), "URL"), "absoluteString"));
        if !url.is_empty() && url != "about:blank" {
            return;
        }
        let body = msg!(event, "body");
        if msg!(body,"isKindOfClass:",Id=>class("NSString");i8) == 0 {
            return;
        }
        let text = string(body);
        let mut parts = text.splitn(3, '\n');
        let cmd = parts.next().unwrap_or("");
        let data = parts.next().unwrap_or("");
        let rows = parts.next().unwrap_or("");
        if APP.with_borrow(|app| app.smoke) {
            match cmd {
                "load" => send("load", ""),
                "save" if rows.is_empty() => send("applied", "\t"),
                "ready" => smoke_check(),
                "ack" if APP.with_borrow(|s| s.benchmark) => probe::ack(),
                _ => (),
            }
            return;
        }
        match cmd {
            "load" => {
                if let Some(message) = APP.with_borrow_mut(|app| app.recovery.take()) {
                    send("recovery", message);
                }
                send("load", &desktop::preference("rules.v1"));
            }
            "pauseTitle" => desktop::pause_title(data == "1"),
            "stop" => CANCEL.store(true, Ordering::Release),
            "login" => desktop::login(data),
            "shortcuts" => desktop::list(),
            "backup" => send("backup", &desktop::preference("rules.backup")),
            "export" | "import" => desktop::files(cmd == "export", data),
            "capture" => APP.with_borrow_mut(|app| unregister(app, false)),
            "restore" | "save" | "map" => apply(data, rows, cmd == "map", cmd == "restore"),
            "pick" => pick(data),
            "test" => {
                if let Some((id, steps)) =
                    rules::parse(rows).and_then(|p| p.tasks.into_iter().next())
                {
                    execute(id, steps);
                } else {
                    send("error", "Không thể chạy cấu hình này.");
                }
            }
            _ => (),
        }
    }
}

unsafe fn show() {
    let window = APP.with_borrow(|app| app.window);
    msg!(window,"makeKeyAndOrderFront:",Id=>NIL; ());
    msg!(msg!(class("NSApplication"),"sharedApplication"),"activateIgnoringOtherApps:",i8=>1; ());
}
extern "C" fn reopen(_: Id, _: Id, _: Id, _: i8) -> i8 {
    unsafe {
        show();
    }
    1
}
extern "C" fn quit(_: Id, _: Id, _: Id) {
    CANCEL.store(true, Ordering::Release);
    APP.with_borrow_mut(|app| unsafe {
        unregister(app, false);
        if let Err(e) = app.remapper.apply(Default::default(), desktop::journal) {
            eprintln!("{e}");
        }
    });
}

unsafe fn content(view: Id) {
    let html = include_str!("../ui/index.html")
        .replace("/*STYLE*/", include_str!("../ui/style.css"))
        .replace("/*CORE*/", include_str!("../ui/core.js"))
        .replace("/*APP*/", include_str!("../ui/app.js"));
    msg!(view,"loadHTMLString:baseURL:",Id=>ns(&html),Id=>NIL);
}
extern "C" fn reload(_: Id, _: Id, view: Id) {
    unsafe {
        content(view);
    }
}

unsafe fn menu(app: Id) {
    let main = msg!(class("NSMenu"), "new");
    for (title, items) in [
        (
            "Macro macOS",
            &[
                ("Ẩn Macro macOS", "hide:", "h"),
                ("Thoát Macro macOS", "terminate:", "q"),
            ][..],
        ),
        (
            "Sửa",
            &[
                ("Hoàn tác", "undo:", "z"),
                ("Cắt", "cut:", "x"),
                ("Sao chép", "copy:", "c"),
                ("Dán", "paste:", "v"),
                ("Chọn tất cả", "selectAll:", "a"),
            ][..],
        ),
        (
            "Cửa sổ",
            &[
                ("Thu nhỏ", "performMiniaturize:", "m"),
                ("Đóng cửa sổ", "performClose:", "w"),
            ][..],
        ),
    ] {
        let item = msg!(class("NSMenuItem"), "new");
        let submenu = msg!(msg!(class("NSMenu"),"alloc"),"initWithTitle:",Id=>ns(title));
        msg!(main,"addItem:",Id=>item; ());
        msg!(item,"setSubmenu:",Id=>submenu; ());
        for (label, action, key) in items {
            msg!(submenu,"addItemWithTitle:action:keyEquivalent:",Id=>ns(label),Id=>sel(action),Id=>ns(key));
        }
    }
    msg!(app,"setMainMenu:",Id=>main; ());
}

// Called only by the isolated macOS smoke job after WebKit renders the starter UI.
unsafe fn smoke_check() {
    let ready =
        APP.with_borrow(|s| s.handler_ready && !s.pause_item.is_null() && !s.stop_item.is_null());
    let mut key = NIL;
    let ok = ready
        && RegisterEventHotKey(
            109,
            0x1b00,
            Pair(SIGNATURE, 0),
            GetEventDispatcherTarget(),
            0,
            &mut key,
        ) == 0
        && UnregisterEventHotKey(key) == 0;
    if !ok {
        std::process::exit(1);
    }
    if !APP.with_borrow(|s| s.benchmark) {
        std::process::exit(0);
    }
    let window = APP.with_borrow(|s| s.window);
    msg!(window,"orderOut:",Id=>NIL;());
    probe::tick(NIL);
}

pub unsafe fn launch() {
    let pool = objc_autoreleasePoolPush();
    let app = msg!(
        addr_of!(OBJC_CLASS_NSApplication) as Id,
        "sharedApplication"
    );
    msg!(app,"setActivationPolicy:",isize=>0;i8);
    let class_delegate = objc_allocateClassPair(class("NSObject"), c"PNDelegate".as_ptr(), 0);
    for (selector, implementation, encoding) in [
        (
            "menuAction:",
            desktop::menu_action as *const c_void,
            c"v@:@",
        ),
        (
            "userContentController:didReceiveScriptMessage:",
            message as *const c_void,
            c"v@:@@",
        ),
        (
            "applicationShouldHandleReopen:hasVisibleWindows:",
            reopen as *const c_void,
            c"c@:@c",
        ),
        ("applicationWillTerminate:", quit as *const c_void, c"v@:@"),
        (
            "webViewWebContentProcessDidTerminate:",
            reload as *const c_void,
            c"v@:@",
        ),
    ] {
        class_addMethod(
            class_delegate,
            sel(selector),
            implementation,
            encoding.as_ptr(),
        );
    }
    objc_registerClassPair(class_delegate);
    let delegate = msg!(class_delegate, "new");
    msg!(app,"setDelegate:",Id=>delegate; ());
    menu(app);
    desktop::status_bar(delegate);
    let bench = std::env::args().any(|arg| arg == "--benchmark");
    APP.with_borrow_mut(|app| app.benchmark = bench);
    let smoke = bench || std::env::args().any(|arg| arg == "--smoke-test");
    APP.with_borrow_mut(|app| app.smoke = smoke);
    if !smoke {
        desktop::recover();
    }
    let frame = Rect(0., 0., 1030., 680.);
    let win = msg!(msg!(class("NSWindow"),"alloc"),"initWithContentRect:styleMask:backing:defer:",
        Rect=>frame,usize=>15,usize=>2,i8=>0);
    msg!(win,"setTitle:",Id=>ns("Macro macOS"); ());
    msg!(win,"setReleasedWhenClosed:",i8=>0; ());
    msg!(win,"setContentMinSize:",Size=>Size(680.,460.); ());
    msg!(win,"center"; ());
    let config = msg!(class("WKWebViewConfiguration"), "new");
    let controller = msg!(config, "userContentController");
    msg!(controller,"addScriptMessageHandler:name:",Id=>delegate,Id=>ns("phim"));
    let view = msg!(msg!(addr_of!(OBJC_CLASS_WKWebView) as Id,"alloc"),"initWithFrame:configuration:",Rect=>frame,Id=>config);
    msg!(view,"setNavigationDelegate:",Id=>delegate; ());
    msg!(win,"setContentView:",Id=>view; ());
    let events = [
        Pair(u32::from_be_bytes(*b"keyb"), 5),
        Pair(u32::from_be_bytes(*b"keyb"), 6),
    ];
    let ready = InstallEventHandler(
        GetEventDispatcherTarget(),
        pressed,
        2,
        events.as_ptr(),
        NIL,
        null_mut(),
    ) == 0;
    APP.with_borrow_mut(|s| {
        s.window = win;
        s.view = view;
        s.handler_ready = ready;
    });
    content(view);
    show();
    msg!(app,"run"; ());
    objc_autoreleasePoolPop(pool);
}
