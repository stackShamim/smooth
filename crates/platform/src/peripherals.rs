//! Asks devices for their batteries that Windows knows nothing about: those of Logitech through their receiver, and game
//! controllers through XInput.
use crate::Post;
use smooth_core::peripherals::hidpp::{self, Question, Trouble, Words, LONG, SELF, SHORT};
use smooth_core::peripherals::{pad, pad_name, tell_apart, Memory, Pace, Seen};
use std::fs::{File, OpenOptions};
use std::os::windows::fs::OpenOptionsExt;
use std::os::windows::io::AsRawHandle;
use std::sync::mpsc::{channel, RecvTimeoutError, Sender};
use std::sync::OnceLock;
use std::time::{Duration, Instant};
use windows::core::*;
use windows::Win32::Devices::DeviceAndDriverInstallation::*;
use windows::Win32::Devices::HumanInterfaceDevice::*;
use windows::Win32::Foundation::*;
use windows::Win32::Storage::FileSystem::{ReadFile, WriteFile, FILE_FLAG_OVERLAPPED};
use windows::Win32::System::LibraryLoader::{GetProcAddress, LoadLibraryExW, LOAD_LIBRARY_SEARCH_SYSTEM32};
use windows::Win32::System::Threading::{CreateEventW, WaitForMultipleObjects};
use windows::Win32::System::IO::{CancelIoEx, GetOverlappedResult, OVERLAPPED};

pub use smooth_core::peripherals::Reading;

/// How long one answer may take. They come within a few milliseconds, or never.
const PATIENCE: Duration = Duration::from_millis(500);

pub enum Cmd {
    /// Whether somebody can see them. Nothing is asked while nobody does.
    Watch(bool),
    /// Something was plugged in or pulled out.
    Changed,
}

/// Reports whenever a battery has another level than before, or there are others.
pub fn start(post: Post<Vec<Reading>>) -> Sender<Cmd> {
    let mut memory = Memory::default();
    worker(post, move || (look(&mut memory), memory.unheard))
}
/// `read` also tells whether somebody is there who has never answered.
fn worker(post: Post<Vec<Reading>>, mut read: impl FnMut() -> (Vec<Reading>, bool) + Send + 'static) -> Sender<Cmd> {
    let (tx, rx) = channel();
    let own = tx.clone();
    crate::util::thread("batteries", move || {
        let (mut notice, mut last) = (None, vec![]);
        let (mut next, mut pace) = (Instant::now(), Pace::default());
        loop {
            let cmd = match &notice {
                Some(_) => rx.recv_timeout(next.saturating_duration_since(Instant::now())),
                None => rx.recv().map_err(|_| RecvTimeoutError::Disconnected),
            };
            match cmd {
                Ok(Cmd::Watch(on)) if on != notice.is_some() => notice = on.then(|| Notice::new(&own)),
                Ok(Cmd::Watch(_)) => {}
                Ok(Cmd::Changed) => next = Instant::now() + pace.changed(),
                Err(RecvTimeoutError::Timeout) => {
                    let (now, unheard) = read();
                    if now != last {
                        last = now.clone();
                        post(now);
                    }
                    next = Instant::now() + pace.read(unheard);
                }
                Err(RecvTimeoutError::Disconnected) => break,
            }
        }
    });
    tx
}

/// Asks all of them, one after the other.
pub fn look(memory: &mut Memory) -> Vec<Reading> {
    let mut all = memory.update(ports().iter().flat_map(Port::devices).collect(), Instant::now());
    for (slot, p) in pads().into_iter().enumerate() {
        let Some((p, percent)) = p.and_then(|p| Some((p, pad(p.battery, p.level)?))) else { continue };
        let (name, bluetooth) = pad_name(p.vendor, p.product).map_or((format!("Controller {}", slot + 1), false), |(n, b)| (n.into(), b));
        all.push(Reading { name, kind: smooth_core::bluetooth::DeviceKind::Gamepad, percent, charging: false, rough: true, bluetooth });
    }
    tell_apart(&mut all);
    all
}

/// Hears from Windows when something with buttons comes or goes, for as long as it is kept.
struct Notice {
    handle: HCMNOTIFICATION,
    /// Where the function below finds it.
    _to: Box<Sender<Cmd>>,
}
impl Notice {
    fn new(to: &Sender<Cmd>) -> Notice {
        let to = Box::new(to.clone());
        let filter = CM_NOTIFY_FILTER {
            cbSize: size_of::<CM_NOTIFY_FILTER>() as u32,
            FilterType: CM_NOTIFY_FILTER_TYPE_DEVICEINTERFACE,
            u: CM_NOTIFY_FILTER_0 { DeviceInterface: CM_NOTIFY_FILTER_0_0 { ClassGuid: GUID_DEVINTERFACE_HID } },
            ..Default::default()
        };
        let mut handle = HCMNOTIFICATION::default();
        // Without it they are still found, a minute later at most.
        unsafe { CM_Register_Notification(&filter, Some(&raw const *to as _), Some(plugged), &mut handle) };
        Notice { handle, _to: to }
    }
}
impl Drop for Notice {
    fn drop(&mut self) {
        if !self.handle.is_invalid() {
            // Waits until nobody is in there any more.
            unsafe { CM_Unregister_Notification(self.handle) };
        }
    }
}
unsafe extern "system" fn plugged(_: HCMNOTIFICATION, to: *const std::ffi::c_void, action: CM_NOTIFY_ACTION, _: *const CM_NOTIFY_EVENT_DATA, _: u32) -> u32 {
    if [CM_NOTIFY_ACTION_DEVICEINTERFACEARRIVAL, CM_NOTIFY_ACTION_DEVICEINTERFACEREMOVAL].contains(&action) {
        let _ = (*to.cast::<Sender<Cmd>>()).send(Cmd::Changed);
    }
    ERROR_SUCCESS.0
}

/// A receiver, or a device on its cable. The short and the long reports have a file each.
struct Port {
    place: String,
    short: Option<File>,
    long: Option<File>,
}
/// All of them by Logitech that speak HID++.
fn ports() -> Vec<Port> {
    let mut all: Vec<Port> = vec![];
    for path in interfaces().unwrap_or_default() {
        let Some(place) = place(&path) else { continue };
        let open = |access| OpenOptions::new().access_mode(access).share_mode(3).custom_flags(FILE_FLAG_OVERLAPPED.0).open(&path).ok();
        // Asked without the right to read, which Windows gives nobody for a mouse or a keyboard.
        let Some(length) = open(0).and_then(|f| vendor(&f)) else { continue };
        if ![SHORT.1, LONG.1].contains(&length) {
            continue;
        }
        let Some(file) = open(GENERIC_READ.0 | GENERIC_WRITE.0) else { continue };
        let i = all.iter().position(|p| p.place == place).unwrap_or_else(|| {
            all.push(Port { place, short: None, long: None });
            all.len() - 1
        });
        *(if length == SHORT.1 { &mut all[i].short } else { &mut all[i].long }) = Some(file);
    }
    all
}
/// What the paths of all parts of one device have in common.
/// `\\?\hid#vid_046d&pid_c547&mi_02&col01#8&1a2b3c4d&0&0000#{…}`, and the other part has `col02` and `0001`.
fn place(path: &str) -> Option<String> {
    let path = path.to_lowercase();
    let mut parts = path.split('#').skip(1);
    let (model, instance) = (parts.next()?, parts.next()?);
    model.starts_with("vid_046d").then_some(())?;
    let model = model.split("&col").next()?;
    Some(format!("{model}#{}", instance.rsplit_once('&').map_or(instance, |i| i.0)))
}
fn interfaces() -> Option<Vec<String>> {
    let list = unsafe {
        let mut n = 0;
        (CM_Get_Device_Interface_List_SizeW(&mut n, &GUID_DEVINTERFACE_HID, None, CM_GET_DEVICE_INTERFACE_LIST_PRESENT) == CR_SUCCESS).then_some(())?;
        let mut b = vec![0u16; n as usize];
        (CM_Get_Device_Interface_ListW(&GUID_DEVINTERFACE_HID, None, &mut b, CM_GET_DEVICE_INTERFACE_LIST_PRESENT) == CR_SUCCESS).then_some(b)?
    };
    Some(list.split(|c| *c == 0).filter(|p| !p.is_empty()).map(String::from_utf16_lossy).collect())
}
/// How long the reports of the maker's own are, if this part has such.
fn vendor(f: &File) -> Option<usize> {
    const OWN: u16 = 0xFF00;
    let (mut data, mut caps) = (PHIDP_PREPARSED_DATA::default(), HIDP_CAPS::default());
    unsafe {
        HidD_GetPreparsedData(handle(f), &mut data).then_some(())?;
        let ok = HidP_GetCaps(data, &mut caps) == HIDP_STATUS_SUCCESS;
        HidD_FreePreparsedData(data);
        (ok && caps.UsagePage == OWN).then_some(caps.InputReportByteLength as usize)
    }
}
fn handle(f: &File) -> HANDLE {
    HANDLE(f.as_raw_handle())
}

impl Port {
    fn devices(&self) -> Vec<Seen> {
        let read = |device| hidpp::read(device, |q| self.ask(q));
        let seen = |device: u8, unit, reading| Seen { place: format!("{}#{device}", self.place), unit, reading };
        match read(SELF) {
            Ok(Some((r, unit))) => vec![seen(SELF, unit, Some(r))],
            // Only a receiver answers in the older protocol.
            Err(Trouble::Receiver(_)) => (1..=6)
                .filter_map(|device| match read(device) {
                    Ok(Some((r, unit))) => Some(seen(device, unit, Some(r))),
                    Ok(None) | Err(Trouble::NOBODY) => None,
                    Err(_) => Some(seen(device, 0, None)),
                })
                .collect(),
            _ => vec![],
        }
    }
    fn ask(&self, q: Question) -> std::result::Result<Words, Trouble> {
        self.answer(q).unwrap_or(Err(Trouble::Silence))
    }
    fn answer(&self, q: Question) -> Option<std::result::Result<Words, Trouble>> {
        let until = Instant::now() + PATIENCE;
        // Whatever it was asked with, the answer may be a short or a long one.
        let ends = [(&self.short, SHORT.1), (&self.long, LONG.1)].into_iter().filter_map(|(f, n)| Some((f.as_ref()?, n)));
        let mut reads: Vec<Transfer> = ends.map(|(f, n)| Transfer::new(f, vec![0; n])).collect::<Option<_>>()?;
        reads.iter_mut().try_for_each(|r| r.read())?;
        let (file, form) = self.short.as_ref().map(|f| (f, SHORT)).or(self.long.as_ref().map(|f| (f, LONG)))?;
        let mut write = Transfer::new(file, q.report(form))?;
        write.write()?;
        first(&[&write], until)?;
        write.done()?;
        listen(&mut reads, &q, until)
    }
}
/// Waits for the answer. The mouse itself and other programs talk here as well, and however much they say, it ends in time.
fn listen(reads: &mut [Transfer], q: &Question, until: Instant) -> Option<std::result::Result<Words, Trouble>> {
    while Instant::now() < until {
        for r in reads.iter_mut().filter(|r| !r.under_way) {
            r.read()?;
        }
        let i = first(&reads.iter().collect::<Vec<_>>(), until)?;
        if let Some(a) = reads[i].done().and_then(|report| q.answer(report)) {
            return Some(a);
        }
    }
    None
}

/// Reading or writing that somebody else gets on with. A mouse that sleeps never answers, and simply reading would wait for
/// that for ever.
struct Transfer<'a> {
    file: &'a File,
    /// Windows writes into both until it is done, so they must not move.
    data: Box<[u8]>,
    state: Box<OVERLAPPED>,
    event: Owned<HANDLE>,
    under_way: bool,
}
impl<'a> Transfer<'a> {
    fn new(file: &'a File, data: Vec<u8>) -> Option<Self> {
        let event = unsafe { Owned::new(CreateEventW(None, true, false, None).ok()?) };
        let state = Box::new(OVERLAPPED { hEvent: *event, ..Default::default() });
        Some(Transfer { file, data: data.into(), state, event, under_way: false })
    }
    fn read(&mut self) -> Option<()> {
        let r = unsafe { ReadFile(handle(self.file), Some(&mut self.data), None, Some(&mut *self.state)) };
        self.begun(r)
    }
    fn write(&mut self) -> Option<()> {
        let r = unsafe { WriteFile(handle(self.file), Some(&self.data), None, Some(&mut *self.state)) };
        self.begun(r)
    }
    fn begun(&mut self, r: Result<()>) -> Option<()> {
        self.under_way = r.is_ok() || r.is_err_and(|e| e.code() == ERROR_IO_PENDING.to_hresult());
        self.under_way.then_some(())
    }
    /// What has arrived, or what was sent. Only after its event.
    fn done(&mut self) -> Option<&[u8]> {
        let mut n = 0;
        self.under_way = false;
        unsafe { GetOverlappedResult(handle(self.file), &*self.state, &mut n, false).ok()? };
        self.data.get(..n as usize)
    }
}
impl Drop for Transfer<'_> {
    fn drop(&mut self) {
        if self.under_way {
            unsafe {
                let _ = CancelIoEx(handle(self.file), Some(&*self.state));
                // Only then does Windows let go of the memory.
                let _ = GetOverlappedResult(handle(self.file), &*self.state, &mut 0, true);
            }
        }
    }
}
/// The first one that is done. When the time is over, even that does not count any more.
fn first(all: &[&Transfer], until: Instant) -> Option<usize> {
    let events: Vec<HANDLE> = all.iter().map(|t| *t.event).collect();
    let left = until.checked_duration_since(Instant::now()).filter(|d| !d.is_zero())?.as_millis() as u32;
    let n = unsafe { WaitForMultipleObjects(&events, false, left) }.0.wrapping_sub(WAIT_OBJECT_0.0) as usize;
    (n < all.len()).then_some(n)
}

/// What XInput says about a controller, in its own numbers.
#[derive(Clone, Copy, Debug)]
pub struct Pad {
    pub battery: u8,
    pub level: u8,
    pub vendor: u16,
    pub product: u16,
}
/// The four places for controllers.
pub fn pads() -> [Option<Pad>; 4] {
    std::array::from_fn(|slot| {
        let x = xinput()?;
        const GAMEPAD: u8 = 0;
        let (mut battery, mut about) = ([0u8; 2], About::default());
        unsafe {
            ((x.battery)(slot as u32, GAMEPAD, &mut battery) == ERROR_SUCCESS.0).then_some(())?;
            if let Some(f) = x.about {
                f(1, slot as u32, 0, &mut about);
            }
        }
        Some(Pad { battery: battery[0], level: battery[1], vendor: about.vendor, product: about.product })
    })
}
/// `XINPUT_CAPABILITIES`, and what the function without a name puts behind it.
#[repr(C)]
#[derive(Default)]
struct About {
    known: [u32; 5],
    vendor: u16,
    product: u16,
    version: u16,
    unknown: [u16; 3],
}
type Battery = unsafe extern "system" fn(u32, u8, *mut [u8; 2]) -> u32;
type Capabilities = unsafe extern "system" fn(u32, u32, u32, *mut About) -> u32;
struct XInput {
    battery: Battery,
    about: Option<Capabilities>,
}
/// Loaded only once somebody wants to know.
fn xinput() -> Option<&'static XInput> {
    static XINPUT: OnceLock<Option<XInput>> = OnceLock::new();
    let load = || unsafe {
        let m = LoadLibraryExW(w!("xinput1_4.dll"), None, LOAD_LIBRARY_SEARCH_SYSTEM32).ok()?;
        type Any = unsafe extern "system" fn() -> isize;
        Some(XInput {
            battery: std::mem::transmute::<Any, Battery>(GetProcAddress(m, s!("XInputGetBatteryInformation"))?),
            // `XInputGetCapabilitiesEx` has only a number.
            about: GetProcAddress(m, PCSTR(108 as _)).map(|f| std::mem::transmute::<Any, Capabilities>(f)),
        })
    };
    XINPUT.get_or_init(load).as_ref()
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn both_parts_of_a_receiver_are_one_place() {
        let path = |model: &str, instance: &str| place(&format!(r"\\?\HID#{model}#{instance}#{{4d1e55b2-f16f-11cf-88cb-001111000030}}"));
        let short = path("VID_046D&PID_C547&MI_02&Col01", "8&1a2b3c4d&0&0000");
        assert!(short.is_some());
        assert_eq!(short, path("VID_046D&PID_C547&MI_02&Col02", "8&1a2b3c4d&0&0001"));
        assert_ne!(short, path("VID_046D&PID_C547&MI_02&Col01", "8&5e6f7a8b&0&0000"), "a second one of the model");
        assert_eq!(path("VID_2DC8&PID_301C", "7&1&0&0000"), None);
    }
    /// A file has its report ready each time it is read, so what others say never ends here.
    #[test]
    fn a_stream_of_other_reports_does_not_hold_us_up() {
        let path = std::env::temp_dir().join(format!("smooth-hidpp-{}", std::process::id()));
        std::fs::write(&path, [SHORT.0, 2, 0, 0, 0, 0, 0]).unwrap();
        let file = OpenOptions::new().read(true).custom_flags(FILE_FLAG_OVERLAPPED.0).open(&path).unwrap();
        let (tx, rx) = channel();
        std::thread::spawn(move || {
            let mut reads = [Transfer::new(&file, vec![0; SHORT.1]).unwrap()];
            let q = Question { device: 1, feature: 0, function: 0, words: [0; 3] };
            let since = Instant::now();
            let answered = listen(&mut reads, &q, since + Duration::from_millis(100)).is_some();
            let _ = tx.send((answered, since.elapsed()));
        });
        let (answered, time) = rx.recv_timeout(Duration::from_secs(5)).expect("it went on past the deadline");
        // Less would mean that the stream had ended by itself.
        assert!(!answered && time >= Duration::from_millis(100) && time < Duration::from_secs(1), "{time:?}");
        let _ = std::fs::remove_file(path);
    }
    #[test]
    fn a_sleeping_mouse_is_soon_reported() {
        let (tx, rx) = channel();
        let mouse = Reading { name: "Mouse".into(), percent: 67, ..Default::default() };
        let (mut looks, said) = (0, mouse.clone());
        let read = move || {
            looks += 1;
            if looks < 3 {
                (vec![], true)
            } else {
                (vec![said.clone()], false)
            }
        };
        let to = worker(std::sync::Arc::new(move |v| drop(tx.send(v))), read);
        assert!(rx.recv_timeout(Duration::from_millis(300)).is_err(), "nobody watches");
        to.send(Cmd::Watch(true)).unwrap();
        assert_eq!(rx.recv_timeout(Duration::from_secs(20)).unwrap(), [mouse]);
    }
    /// XInput writes that much, whatever we expect.
    #[test]
    fn room_for_all_that_is_known_about_a_controller() {
        assert_eq!((size_of::<About>(), std::mem::offset_of!(About, vendor)), (32, 20));
    }
}
