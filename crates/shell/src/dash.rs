//! The dashboard fills a screen with everything that is measured. Unlike the bar it is a window among others: they may cover it.
use crate::app::App;
use crate::overlay::{self, Slot};
use crate::state::*;
use crate::surface::{Cx, Place, Surface};
use crate::ui::{Ctx, Role};
use crate::views::{dash::PARTS, topic};
use crate::win::{self, Button, Ev, Touch};
use crate::{acts::At, layout};
use smooth_compose::parts::Lens;
use smooth_compose::{Bitmap, Gfx, GlassStyle, Layer};
use smooth_core::color::Color;
use smooth_core::config::{Edge, Island};
use smooth_core::{dash, rect, Rect};
use smooth_motion::Motion;
use smooth_platform::util::{self, Monitor};
use std::rc::Rc;
use std::time::Instant;
use windows::core::*;
use windows::Win32::System::WinRT::Composition::ICompositorDesktopInterop;
use windows::UI::Composition::ContainerVisual;
use windows::UI::Composition::Desktop::DesktopWindowTarget;

type At1 = (Island, Place);

pub struct Dash {
    pub m: Monitor,
    pub win: isize,
    pub scale: f32,
    gfx: Rc<Gfx>,
    _target: DesktopWindowTarget,
    root: ContainerVisual,
    ctx: Ctx,
    style: GlassStyle,
    wall: Option<Layer>,
    back: Option<Layer>,
    lens: Lens,
    parts: Vec<(Island, Surface)>,
    /// Where the parts begin beside a bar at the left or the upper edge of the screen.
    from: (f32, f32),
    hover: Option<At1>,
    held: Option<(At1, Button)>,
    /// The window it comes below; in front of all if there is none.
    under: Option<isize>,
}

impl Dash {
    /// `bar`: that screen has one, and it keeps its place.
    pub fn new(gfx: &Rc<Gfx>, st: &State, m: &Monitor, bar: bool) -> Result<Dash> {
        let usual = m.scale * st.cfg.general.size / 100.0;
        let strip = if bar { (layout::strip(st) * usual).round() } else { 0.0 };
        let edge = st.cfg.bar.edge;
        // The background goes on behind the bar, so there is no edge where the desktop would begin.
        let from = match edge {
            Edge::Top => (0.0, strip),
            Edge::Left => (strip, 0.0),
            _ => (0.0, 0.0),
        };
        let (w, h) = if edge.upright() { (m.w as f32 - strip, m.h as f32) } else { (m.w as f32, m.h as f32 - strip) };
        let scale = dash::zoom(usual, m.scale, w, h);
        let win = win::plain(m.x, m.y, m.w, m.h)?;
        let make = || -> Result<Dash> {
            let c = &gfx.compositor;
            let target = unsafe { c.cast::<ICompositorDesktopInterop>()?.CreateDesktopWindowTarget(util::hwnd(win), false)? };
            let root = c.CreateContainerVisual()?;
            target.SetRoot(&root)?;
            Ok(Dash {
                m: m.clone(),
                win,
                scale,
                gfx: gfx.clone(),
                _target: target,
                root,
                ctx: Ctx { apps: 0, monitor: m.id, w: w / scale, h: h / scale },
                style: overlay::glass(gfx, st, (scale, Edge::Bottom), true, None, &mut None)?,
                wall: None,
                back: None,
                lens: Lens::new(gfx)?,
                parts: vec![],
                from: (from.0 / scale, from.1 / scale),
                hover: None,
                held: None,
                under: None,
            })
        };
        make().inspect_err(|_| win::destroy(win))
    }
    fn cx<'a>(&'a self, st: &'a State, motion: Motion) -> Cx<'a> {
        Cx { gfx: &self.gfx, st, motion, ctx: self.ctx, scale: self.scale, lens: &self.lens }
    }
    /// Its glass lies on the desktop picture, blurred, whatever the bar's is made of: windows shining through would make the curves hard to
    /// read, and blurring a video all the time is work for the graphics card that a game needs.
    pub fn restyle(&mut self, st: &State, motion: Motion, solid: bool, wall: Option<&Rc<Bitmap>>) -> Result<()> {
        let wall = wall.filter(|_| !solid);
        self.style = overlay::glass(&self.gfx, st, (self.scale, Edge::Bottom), wall.is_none(), wall, &mut self.wall)?;
        let back = self.gfx.layer()?;
        let (w, h) = wall.map_or((1.0, 1.0), |b| (b.w as f32, b.h as f32));
        back.paint(w, h, 1.0, |p| match wall {
            Some(b) => p.image(b, p.area(), 0.0, 1.0),
            None => p.fill(p.area(), 0.0, st.pal.solid.mix(Color { r: 0.0, g: 0.0, b: 0.0, a: 1.0 }, 0.35)),
        })?;
        back.stretch()?;
        back.visual.SetSize(windows_numerics::Vector2 { X: self.m.w as f32, Y: self.m.h as f32 })?;
        self.root.Children()?.InsertAtBottom(&back.visual)?;
        if let Some(old) = self.back.replace(back) {
            self.root.Children()?.Remove(&old.visual)?;
        }
        let mut parts = std::mem::take(&mut self.parts);
        let cx = self.cx(st, motion);
        let done = parts.iter_mut().try_for_each(|(_, s)| s.redo(&cx, &self.style));
        self.parts = parts;
        done
    }
    pub fn refresh(&mut self, st: &State, motion: Motion, dirty: u32) -> Result<()> {
        let mut parts = std::mem::take(&mut self.parts);
        let first = parts.is_empty();
        let places = dash::arrange(self.ctx.w, self.ctx.h, false);
        for (_, s) in parts.split_off(parts.len().min(places.len())) {
            self.root.Children()?.Remove(&s.glass.root)?;
        }
        let cx = self.cx(st, motion);
        for (n, (i, r)) in PARTS.into_iter().zip(places).enumerate() {
            let what = What::Dash(i);
            // Where one reads from the right, the first is there.
            let x = if st.rtl { self.ctx.w - r.right() } else { r.x };
            let r = rect(x, r.y, r.w, r.h).offset(self.from.0, self.from.1);
            if n >= parts.len() {
                let s = Surface::new(&cx, &self.style, (self.m.w as f32, self.m.h as f32), &what, r, (0.5, 0.5))?;
                self.root.Children()?.InsertAtTop(&s.glass.root)?;
                s.glass.pop_in((r.cx() * self.scale, r.cy() * self.scale), motion.popover())?;
                parts.push((i, s));
            } else {
                parts[n].1.update(&cx, &what, r, dirty, None)?;
            }
        }
        self.parts = parts;
        if first {
            win::visible(self.win, true);
            match self.under.take() {
                Some(w) => win::below(self.win, w),
                None => win::to_front(self.win),
            }
        }
        Ok(())
    }
    pub fn tick(&mut self, now: Instant) -> Option<Instant> {
        self.parts.iter_mut().filter_map(|p| p.1.tick(now)).min()
    }
    fn point(&self, x: i32, y: i32) -> (f32, f32) {
        ((x - self.m.x) as f32 / self.scale, (y - self.m.y) as f32 / self.scale)
    }
    fn hit(&self, x: i32, y: i32) -> Option<At1> {
        let (x, y) = self.point(x, y);
        self.parts.iter().find_map(|(i, s)| {
            let (x, y) = s.local(x, y)?;
            Some((*i, s.page.hit(x, y)?))
        })
    }
    /// What is there, and where on the desktop.
    fn spot(&self, (i, p): At1) -> Option<(&crate::ui::Spot, Rect)> {
        let s = &self.parts.iter().find(|x| x.0 == i)?.1;
        Some((s.page.spot(p)?, s.page.place(p)?.offset(s.rect.x, s.rect.y)))
    }
    fn point_at(&mut self, st: &State, motion: Motion, at: Option<At1>) {
        if at == self.hover {
            return;
        }
        self.hover = at;
        let mut parts = std::mem::take(&mut self.parts);
        let cx = self.cx(st, motion);
        for (i, s) in &mut parts {
            let _ = s.page.hover(&cx, at.filter(|a| a.0 == *i).map(|a| a.1));
        }
        self.parts = parts;
    }
}

impl Drop for Dash {
    fn drop(&mut self) {
        win::destroy(self.win);
    }
}

impl App {
    /// Whether somebody can see the dashboard. What is full screen lies on top of it.
    pub fn dash_seen(&self) -> bool {
        self.awake() && self.dash.is_some() && !self.dash_below
    }
    pub fn open_dash(&mut self, monitor: isize) {
        if let Some(d) = self.dash.as_ref().filter(|d| d.m.id == monitor) {
            return win::to_front(d.win);
        }
        self.dash = None;
        let Some(m) = util::monitors().into_iter().find(|m| m.id == monitor) else { return };
        let key = self.st.displays.iter().find(|d| d.monitor == monitor).map_or(m.name.clone(), |d| d.key.clone());
        if self.st.processor.is_empty() {
            self.st.processor = smooth_platform::clock::name();
        }
        let bar = self.screens.iter().any(|s| s.m.id == monitor);
        // Millions of pixels every second: on the processor that would be most of the work there is.
        let Ok(d) = self.gfx.on_card().and_then(|g| Dash::new(&g, &self.st, &m, bar)) else { return };
        self.dash = Some(d);
        self.style_dash();
        self.wallpaper();
        self.dirty |= topic::VIEW | topic::STATS;
        self.later(crate::app::Tick::Stats, 0);
        self.set(|c| (c.dashboard.open, c.dashboard.screen) = (true, key));
    }
    pub fn close_dash(&mut self) {
        self.dash = None;
        self.st.past.clear();
        self.st.lists.clear();
        self.set(|c| c.dashboard.open = false);
        self.later(crate::app::Tick::Trim, 5000);
        self.dirty |= topic::STATS;
    }
    /// Put it back where it was, after a start or when the screens have changed.
    pub fn restore_dash(&mut self) {
        // What lay on it stays there.
        let under = self.dash.take().and_then(|d| win::above(d.win));
        let c = &self.st.cfg.dashboard;
        if !c.open {
            return;
        }
        // Its screen may only be switched off for the moment, so the choice stays.
        let named = || util::monitors().iter().find(|m| m.name == c.screen).map(|m| m.id);
        let Some(id) = self.st.displays.iter().find(|d| d.key == c.screen).map(|d| d.monitor).or_else(named) else { return };
        self.open_dash(id);
        if let Some(d) = &mut self.dash {
            d.under = under;
        }
    }
    /// Something happened on the dashboard. Everything else gets its event back.
    pub fn on_dash(&mut self, e: Ev) -> Option<Ev> {
        let Some(d) = self.dash.as_mut() else { return Some(e) };
        let (Ev::Move(h, ..) | Ev::Leave(h) | Ev::Press(h, ..) | Ev::Release(h, ..) | Ev::Wheel(h, ..) | Ev::Touch(h, ..) | Ev::Active(h, _)) = &e else { return Some(e) };
        if *h != d.win {
            return Some(e);
        }
        // A finger points at nothing, it only presses.
        let e = match e {
            Ev::Touch(h, Touch::Down, x, y) => Ev::Press(h, Button::Left, x, y),
            Ev::Touch(h, Touch::Up, x, y) => Ev::Release(h, Button::Left, x, y),
            Ev::Touch(_, Touch::Lost, ..) => {
                d.held = None;
                return None;
            }
            e => e,
        };
        match e {
            Ev::Move(_, x, y) => {
                let at = d.hit(x, y);
                win::text_cursor(at.and_then(|a| d.spot(a)).is_some_and(|s| s.0.role == Role::Field));
                d.point_at(&self.st, self.motion, at);
            }
            Ev::Leave(_) => d.point_at(&self.st, self.motion, None),
            Ev::Press(_, b, x, y) => {
                d.held = d.hit(x, y).map(|a| (a, b));
                win::to_front(d.win);
                // Clicking anywhere else closes what is open.
                self.close(false);
            }
            Ev::Release(_, b, x, y) => {
                let at = d.hit(x, y);
                let (a, _) = d.held.take().filter(|h| Some(h.0) == at && h.1 == b)?;
                let (act, r) = d.spot(a).map(|(s, r)| (if b == Button::Right { s.alt.clone() } else { s.act.clone() }, r))?;
                if b != Button::Middle {
                    self.dash_act(act, r, (x, y));
                }
            }
            _ => {}
        }
        None
    }
    fn dash_act(&mut self, act: Act, from: Rect, (x, y): (i32, i32)) {
        let Some(monitor) = self.dash.as_ref().map(|d| d.m.id) else { return };
        // Menus are at home with the bar, which has a scale of its own.
        let (x, y) = self.screen(monitor).map_or((0.0, 0.0), |s| s.desktop_point(x, y));
        if matches!(act, Act::Open(_)) && self.screen(monitor).is_none() {
            return;
        }
        self.act(act, At { monitor, slot: Slot::Pop, from, x, y });
    }
    pub fn style_dash(&mut self) {
        let (solid, wall) = (self.solid(), self.dash.as_ref().and_then(|d| self.wall_of(d.m.id)));
        if let Some(d) = &mut self.dash {
            let _ = d.restyle(&self.st, self.motion, solid, wall.as_ref());
        }
    }
    pub fn refresh_dash(&mut self, dirty: u32) {
        // Nobody would see it, and the bars on other screens go on being measured.
        let dirty = if self.dash_seen() { dirty } else { dirty & !topic::STATS };
        let Some(d) = &mut self.dash else { return };
        // Its device can be taken away as well.
        if d.refresh(&self.st, self.motion, dirty).is_err() && d.gfx.recover() {
            self.style_dash();
            if let Some(d) = &mut self.dash {
                let _ = d.refresh(&self.st, self.motion, topic::ALL);
            }
        }
    }
    /// How long until the dashboard has something to do.
    pub fn tick_dash(&mut self, now: Instant) -> Option<Instant> {
        self.dash.as_mut()?.tick(now)
    }
}
