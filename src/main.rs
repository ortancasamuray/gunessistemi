//! Güneş Sistemi: dokunmatik tahtalar için etkileşimli 3B Güneş Sistemi modeli.
//!
//! Kullanım:
//!   gunessistemi                        tam ekran
//!   GUNESSISTEMI_PENCERE=1 gunessistemi 1600×900 pencerede
//!   gunessistemi --onizleme DİZİN       pencere açmadan örnek görünümleri PNG yazar
//!   GUNESSISTEMI_OLCUM=1 …              saniyede bir kare süresi yazar
//!
//! Dokunma: tek parmakla sürükle → döndür; iki parmak → yakınlaştır; gök
//! cismine dokun → seç ve ona uç; çift dokun → daha yakına git.
//! Fare: sürükle, tekerlek, tıkla. Klavye: Boşluk oynat/durdur, ←/→ hız,
//! +/− yakınlaştır, 0–9 gök cisimleri, Y yörüngeler, A adlar, G gerçek ölçek,
//! Ş/H şimdi, Home genel görünüm, F11 tam ekran, Esc kartı kapat / çık.

mod app;
mod astro;
mod bodies;
mod galaxy;
mod gfx;
mod hakkinda;
mod math;
mod nasa;
mod noise;
mod objects;
mod render;
mod scene;
mod stars;
mod structure;
mod texture;
mod ui;

use std::num::NonZeroU32;
use std::rc::Rc;
use std::sync::Arc;
use std::time::{Duration, Instant};

use tiny_skia::Pixmap;
use winit::application::ApplicationHandler;
use winit::dpi::{LogicalSize, PhysicalPosition};
use winit::event::{ElementState, MouseButton, MouseScrollDelta, TouchPhase, WindowEvent};
use winit::event_loop::{ActiveEventLoop, ControlFlow, EventLoop};
use winit::keyboard::{Key, KeyCode, NamedKey, PhysicalKey};
use winit::window::{Fullscreen, Window, WindowId};

use app::Sim;
use gfx::Fonts;
use render::{Assets, Options, Renderer, ASSET_COUNT};
use ui::Action;

const MOUSE_ID: u64 = u64::MAX;
const FAST: Duration = Duration::from_micros(16_667);
const SLOW: Duration = Duration::from_millis(250);
/// Bundan yavaş tam karede kamera hareketi yarım çözünürlükte çizilir (ms)
const COARSE_MS: f64 = 45.0;

struct Gfx {
    window: Rc<Window>,
    surface: softbuffer::Surface<Rc<Window>, Rc<Window>>,
}

struct App {
    gfx: Option<Gfx>,
    pm: Pixmap,
    fonts: Fonts,
    renderer: Renderer,
    assets: Arc<Assets>,
    sim: Sim,
    cursor: PhysicalPosition<f64>,
    mouse_down: bool,
    last_touch: Option<Instant>,
    last: Instant,
    next_frame: Instant,
    last_draw: Instant,
    /// Son tam çözünürlüklü karenin çizim süresi
    full_ms: f64,
    ready_seen: usize,
    stats: Option<(Instant, u32, Duration)>,
}

/// Bir kareyi çizer (pencere ve önizleme ortak).
fn draw_frame(pm: &mut Pixmap, fonts: &mut Fonts, renderer: &mut Renderer, assets: &Assets, sim: &mut Sim) {
    let (w, h) = (pm.width(), pm.height());
    sim.ui = (w as f64 / 1920.0).min(h as f64 / 1080.0);
    let view = scene::View::new(&sim.cam, w, h);
    let opt = Options {
        orbits: sim.show_orbits,
        labels: sim.show_labels,
        selected: sim.selected,
        focus: sim.focus,
        ui: sim.ui as f32,
        cloud_drift: sim.cloud_drift as f32,
        label_bottom: pm.height() as f32 - ui::BAR_H * sim.ui as f32,
        coarse: sim.coarse,
        cam_dist: sim.cam.dist,
        helix: sim.helix_opt(),
        cutaway: sim.cutaway(),
        anim: sim.started.elapsed().as_secs_f64(),
        label_left: ui::LEFT_W * sim.ui as f32,
        label_right: if sim.selected.is_some() {
            pm.width() as f32 - (ui::CARD_W + 2.0 * ui::CARD_MARGIN) * sim.ui as f32
        } else {
            f32::INFINITY
        },
    };
    sim.on_screen = renderer.draw(pm, &sim.scene, &view, assets, fonts, &opt);
    let ready = assets.ready_count();
    let loading = (ready < ASSET_COUNT).then_some((ready, ASSET_COUNT));
    sim.buttons = ui::draw(pm, fonts, sim, loading);
}

impl App {
    fn resize(&mut self, w: u32, h: u32) {
        let (w, h) = (w.max(1), h.max(1));
        if let Some(p) = Pixmap::new(w, h) {
            self.pm = p;
        }
        if let Some(g) = &mut self.gfx {
            if let (Some(nw), Some(nh)) = (NonZeroU32::new(w), NonZeroU32::new(h)) {
                let _ = g.surface.resize(nw, nh);
            }
        }
        self.sim.dirty = true;
    }

    fn frame_interval(&self) -> Duration {
        if self.sim.animating() || self.sim.dirty || self.assets.ready_count() < ASSET_COUNT {
            FAST
        } else {
            SLOW
        }
    }

    fn frame(&mut self) {
        let now = Instant::now();
        let dt = (now - self.last).as_secs_f64();
        self.last = now;
        self.sim.update(dt);
        let ready = self.assets.ready_count();
        if ready != self.ready_seen {
            self.ready_seen = ready;
            self.sim.dirty = true;
        }
        // Tam çözünürlükte kare yavaşsa kamera hareketi sırasında kaba çiz;
        // hareket bitince bir kez tam çiz
        let coarse = self.sim.camera_moving() && self.full_ms > COARSE_MS;
        if self.sim.coarse && !coarse {
            self.sim.dirty = true;
        }
        self.sim.coarse = coarse;
        // Gerçek zamanda ve hareketsizken saniyede ~4 kare yeter
        let idle = !self.sim.animating() && !self.sim.dirty;
        if idle && self.last_draw.elapsed() < SLOW {
            return;
        }
        self.last_draw = now;
        self.sim.dirty = false;
        let t = Instant::now();
        draw_frame(&mut self.pm, &mut self.fonts, &mut self.renderer, &self.assets, &mut self.sim);
        if !coarse {
            self.full_ms = t.elapsed().as_secs_f64() * 1000.0;
        }
        let (w, h) = (self.pm.width() as usize, self.pm.height() as usize);
        if let Some(g) = &mut self.gfx {
            if let Ok(mut buf) = g.surface.buffer_mut() {
                if buf.len() == w * h {
                    for (d, s) in buf.iter_mut().zip(self.pm.data().chunks_exact(4)) {
                        *d = u32::from_le_bytes([s[0], s[1], s[2], 0]);
                    }
                    let _ = buf.present();
                }
            }
        }
        if let Some((since, frames, total)) = &mut self.stats {
            *frames += 1;
            *total += now.elapsed();
            if since.elapsed() >= Duration::from_secs(1) {
                let n = (*frames).max(1);
                eprintln!("{} kare/sn, kare başına {:.1} ms", n, total.as_secs_f64() * 1000.0 / n as f64);
                (*since, *frames, *total) = (Instant::now(), 0, Duration::ZERO);
            }
        }
    }

    fn key(&mut self, code: Option<KeyCode>, logical: &Key, el: &ActiveEventLoop) {
        let s = &mut self.sim;
        s.dirty = true;
        if let Key::Character(c) = logical {
            match c.as_str() {
                "y" | "Y" => return s.act(Action::Orbits),
                "a" | "A" => return s.act(Action::Labels),
                "g" | "G" => return s.act(Action::Scale),
                "s" | "S" => return s.act(Action::Helix),
                "i" | "I" | "ı" | "İ" => return s.act(Action::Structure),
                "ş" | "Ş" | "h" | "H" => return s.act(Action::Now),
                "+" => return s.act(Action::ZoomIn),
                "-" => return s.act(Action::ZoomOut),
                _ => {}
            }
        }
        if let Key::Named(n) = logical {
            match n {
                NamedKey::Space => return s.act(Action::PlayPause),
                NamedKey::ArrowLeft => return s.act(Action::Slower),
                NamedKey::ArrowRight => return s.act(Action::Faster),
                NamedKey::Home => return s.act(Action::Overview),
                NamedKey::Escape => {
                    if s.about {
                        s.act(Action::About);
                    } else if s.selected.is_some() {
                        s.act(Action::CloseInfo);
                    } else {
                        el.exit();
                    }
                    return;
                }
                NamedKey::F11 => {
                    if let Some(gfx) = &self.gfx {
                        let fs = gfx.window.fullscreen().is_some();
                        gfx.window.set_fullscreen(if fs { None } else { Some(Fullscreen::Borderless(None)) });
                    }
                    return;
                }
                _ => {}
            }
        }
        let digit = match code {
            Some(KeyCode::Digit0) => Some(0),
            Some(KeyCode::Digit1) => Some(1),
            Some(KeyCode::Digit2) => Some(2),
            Some(KeyCode::Digit3) => Some(3),
            Some(KeyCode::Digit4) => Some(4),
            Some(KeyCode::Digit5) => Some(5),
            Some(KeyCode::Digit6) => Some(6),
            Some(KeyCode::Digit7) => Some(7),
            Some(KeyCode::Digit8) => Some(8),
            Some(KeyCode::Digit9) => Some(9),
            Some(KeyCode::NumpadAdd) => return s.act(Action::ZoomIn),
            Some(KeyCode::NumpadSubtract) => return s.act(Action::ZoomOut),
            _ => None,
        };
        if let Some(d) = digit {
            s.act(Action::Focus(d));
        }
    }

    fn mouse_allowed(&self) -> bool {
        self.last_touch.is_none_or(|t| t.elapsed() > Duration::from_millis(800))
    }
}

impl ApplicationHandler for App {
    fn resumed(&mut self, el: &ActiveEventLoop) {
        if self.gfx.is_some() {
            return;
        }
        let windowed = std::env::var_os("GUNESSISTEMI_PENCERE").is_some();
        let mut attrs = Window::default_attributes().with_title("Güneş Sistemi");
        #[cfg(target_os = "linux")]
        {
            use winit::platform::wayland::WindowAttributesExtWayland;
            attrs = attrs.with_name("gunessistemi", "gunessistemi");
        }
        attrs = if windowed {
            attrs.with_inner_size(LogicalSize::new(1600.0, 900.0))
        } else {
            attrs.with_fullscreen(Some(Fullscreen::Borderless(None)))
        };
        let window = Rc::new(el.create_window(attrs).expect("pencere açılamadı"));
        let context = softbuffer::Context::new(window.clone()).expect("softbuffer bağlamı");
        let surface = softbuffer::Surface::new(&context, window.clone()).expect("softbuffer yüzeyi");
        let size = window.inner_size();
        self.gfx = Some(Gfx { window: window.clone(), surface });
        self.resize(size.width, size.height);
        window.request_redraw();
    }

    fn window_event(&mut self, el: &ActiveEventLoop, _id: WindowId, event: WindowEvent) {
        match event {
            WindowEvent::CloseRequested => el.exit(),
            WindowEvent::Resized(s) => self.resize(s.width, s.height),
            WindowEvent::Touch(t) => {
                self.last_touch = Some(Instant::now());
                let (x, y) = (t.location.x, t.location.y);
                match t.phase {
                    TouchPhase::Started => self.sim.pointer_down(t.id, x, y),
                    TouchPhase::Moved => self.sim.pointer_move(t.id, x, y),
                    TouchPhase::Ended => self.sim.pointer_up(t.id, x, y),
                    TouchPhase::Cancelled => self.sim.pointer_cancel(t.id),
                }
            }
            WindowEvent::CursorMoved { position, .. } => {
                self.cursor = position;
                if self.mouse_down {
                    self.sim.pointer_move(MOUSE_ID, position.x, position.y);
                }
            }
            WindowEvent::MouseInput { state, button: MouseButton::Left, .. } => {
                let pressed = state == ElementState::Pressed;
                if pressed && !self.mouse_allowed() {
                    return;
                }
                if pressed == self.mouse_down {
                    return;
                }
                self.mouse_down = pressed;
                let (x, y) = (self.cursor.x, self.cursor.y);
                if pressed {
                    self.sim.pointer_down(MOUSE_ID, x, y);
                } else {
                    self.sim.pointer_up(MOUSE_ID, x, y);
                }
            }
            WindowEvent::MouseWheel { delta, .. } => {
                let d = match delta {
                    MouseScrollDelta::LineDelta(_, y) => y as f64,
                    MouseScrollDelta::PixelDelta(p) => p.y / 60.0,
                };
                self.sim.zoom(1.15f64.powf(-d));
            }
            WindowEvent::KeyboardInput { event, .. } => {
                if event.state == ElementState::Pressed {
                    let code = match event.physical_key {
                        PhysicalKey::Code(c) => Some(c),
                        _ => None,
                    };
                    self.key(code, &event.logical_key, el);
                }
            }
            WindowEvent::RedrawRequested => {
                self.frame();
                if self.sim.quit {
                    el.exit();
                }
            }
            _ => {}
        }
    }

    fn about_to_wait(&mut self, el: &ActiveEventLoop) {
        let now = Instant::now();
        if now >= self.next_frame {
            if let Some(g) = &self.gfx {
                g.window.request_redraw();
            }
            let step = self.frame_interval();
            self.next_frame += FAST;
            if self.next_frame < now {
                self.next_frame = now + FAST;
            }
            if step > FAST {
                // Hareketsizken seyrek uyan; dokunma gelince olay döngüsü zaten uyanır
                self.next_frame = now + FAST.max(step / 4);
            }
        }
        el.set_control_flow(ControlFlow::WaitUntil(self.next_frame));
    }
}

/// Pencere açmadan örnek görünümleri PNG olarak kaydeder.
fn preview(dir: &str) -> Result<(), String> {
    std::fs::create_dir_all(dir).map_err(|e| e.to_string())?;
    let mut fonts = Fonts::load()?;
    let assets = Assets::new();
    let t0 = Instant::now();
    assets.generate_all();
    eprintln!("dokular: {:.0} ms", t0.elapsed().as_secs_f64() * 1000.0);
    let mut pm = Pixmap::new(1920, 1080).ok_or("tuval")?;
    let mut renderer = Renderer::new();
    // Sabit tarih: önizlemeler her seferinde aynı olsun
    let jd = std::env::var("GUNESSISTEMI_JD").ok().and_then(|s| s.parse().ok()).unwrap_or(2_461_392.0);
    let mut sim = Sim::new(jd);
    sim.playing = false;
    let settle = |sim: &mut Sim, secs: f64| {
        let mut t = 0.0;
        while t < secs {
            sim.update(1.0 / 30.0);
            t += 1.0 / 30.0;
        }
    };
    let mut save = |sim: &mut Sim, name: &str| -> Result<(), String> {
        // Ölçüm: aynı kareyi birkaç kez çiz
        let t = Instant::now();
        let n = 3;
        for _ in 0..n {
            draw_frame(&mut pm, &mut fonts, &mut renderer, &assets, sim);
            renderer_invalidate(&mut renderer);
        }
        let ms = t.elapsed().as_secs_f64() * 1000.0 / n as f64;
        let mut out = pm.clone();
        // BGRA → RGBA
        for px in out.data_mut().chunks_exact_mut(4) {
            px.swap(0, 2);
        }
        let path = format!("{dir}/{name}.png");
        out.save_png(&path).map_err(|e| e.to_string())?;
        println!("{path}  ({ms:.1} ms/kare)");
        Ok(())
    };
    sim.started -= Duration::from_secs(60);
    settle(&mut sim, 0.1);
    save(&mut sim, "01-genel")?;
    sim.act(Action::About);
    save(&mut sim, "00-hakkinda")?;
    sim.act(Action::About);
    sim.select(bodies::EARTH);
    settle(&mut sim, 2.0);
    save(&mut sim, "02-dunya")?;
    sim.cam.yaw += 0.5;
    sim.zoom(0.45);
    settle(&mut sim, 0.1);
    save(&mut sim, "03-dunya-yakin")?;
    sim.select(bodies::SATURN);
    settle(&mut sim, 2.0);
    sim.cam.pitch = 0.35;
    settle(&mut sim, 0.1);
    save(&mut sim, "04-saturn")?;
    sim.select(5);
    settle(&mut sim, 2.0);
    save(&mut sim, "05-jupiter")?;
    sim.zoom(3.0);
    settle(&mut sim, 0.1);
    save(&mut sim, "06-jupiter-uydulari")?;
    sim.select(bodies::MOON);
    settle(&mut sim, 2.0);
    save(&mut sim, "07-ay")?;
    sim.select(4);
    settle(&mut sim, 2.0);
    save(&mut sim, "08-mars")?;
    sim.select(bodies::SUN);
    settle(&mut sim, 2.0);
    save(&mut sim, "09-gunes")?;
    sim.overview();
    settle(&mut sim, 2.0);
    sim.act(Action::Scale);
    settle(&mut sim, 2.5);
    save(&mut sim, "10-gercek-olcek")?;
    sim.act(Action::Scale);
    sim.select(9);
    settle(&mut sim, 2.5);
    save(&mut sim, "11-pluton")?;
    sim.select(bodies::EARTH);
    settle(&mut sim, 2.0);
    sim.selected = None;
    sim.zoom(0.3);
    settle(&mut sim, 0.1);
    save(&mut sim, "12-dunya-tam-ekran")?;
    sim.coarse = true;
    save(&mut sim, "13-dunya-hareket-sirasinda")?;
    sim.coarse = false;
    let star_named = |n: &str| objects::star(stars::STARS.iter().position(|s| s.name == n).unwrap());
    sim.act(Action::Scope(1));
    settle(&mut sim, 4.0);
    save(&mut sim, "14-yakin-yildizlar")?;
    sim.select(objects::star(0));
    settle(&mut sim, 4.5);
    save(&mut sim, "15-proxima")?;
    sim.select(objects::exo(0, 1));
    settle(&mut sim, 3.0);
    save(&mut sim, "16-proxima-b")?;
    sim.select(star_named("TRAPPIST-1"));
    settle(&mut sim, 4.5);
    save(&mut sim, "17-trappist-1")?;
    sim.selected = None;
    sim.fly_to(bodies::SUN, Some(4_000.0 * stars::LY));
    settle(&mut sim, 4.5);
    save(&mut sim, "18-galaksiden-cikis")?;
    sim.act(Action::Scope(2));
    settle(&mut sim, 5.0);
    save(&mut sim, "19-samanyolu")?;
    {
        let g = galaxy::frame();
        let d = (g.gy + g.n * 0.12).norm();
        sim.cam.yaw = d.y.atan2(d.x);
        sim.cam.pitch = d.z.asin();
    }
    settle(&mut sim, 0.1);
    save(&mut sim, "20-samanyolu-yandan")?;
    // Sarmal görünüm
    sim.overview();
    settle(&mut sim, 3.0);
    sim.act(Action::Helix);
    settle(&mut sim, 3.0);
    save(&mut sim, "21-sarmal")?;
    sim.select(bodies::EARTH);
    settle(&mut sim, 3.0);
    sim.selected = None;
    sim.zoom(4.0);
    settle(&mut sim, 1.0);
    save(&mut sim, "22-sarmal-dunya-ay")?;
    sim.selected = None;
    sim.overview();
    settle(&mut sim, 3.0);
    sim.act(Action::Scale);
    settle(&mut sim, 3.0);
    save(&mut sim, "23-sarmal-gercek-olcek")?;
    // İç yapı
    sim.act(Action::Helix);
    sim.act(Action::Scale);
    sim.playing = false;
    settle(&mut sim, 3.0);
    for (b, name) in [(bodies::EARTH, "24-ic-yapi-dunya"), (bodies::SUN, "25-ic-yapi-gunes"), (5, "26-ic-yapi-jupiter"), (7, "27-ic-yapi-uranus"), (bodies::MOON, "28-ic-yapi-ay")] {
        sim.select(b);
        if !sim.structure {
            sim.act(Action::Structure);
        }
        settle(&mut sim, 3.0);
        save(&mut sim, name)?;
    }
    sim.act(Action::CloseInfo);
    Ok(())
}

fn renderer_invalidate(r: &mut Renderer) {
    *r = Renderer::new();
}

fn main() {
    let args: Vec<String> = std::env::args().collect();
    if let Some(i) = args.iter().position(|a| a == "--onizleme") {
        let dir = args.get(i + 1).map(String::as_str).unwrap_or("gunessistemi-onizleme");
        if let Err(e) = preview(dir) {
            eprintln!("gunessistemi: {e}");
            std::process::exit(1);
        }
        return;
    }
    let fonts = match Fonts::load() {
        Ok(f) => f,
        Err(e) => {
            eprintln!("gunessistemi: {e}");
            std::process::exit(1);
        }
    };
    let assets = Arc::new(Assets::new());
    {
        let a = assets.clone();
        std::thread::spawn(move || a.generate_all());
    }
    let event_loop = EventLoop::new().expect("olay döngüsü");
    let now = Instant::now();
    let mut app = App {
        gfx: None,
        pm: Pixmap::new(1920, 1080).expect("tuval"),
        fonts,
        renderer: Renderer::new(),
        assets,
        sim: Sim::new(app::now_jd()),
        cursor: PhysicalPosition::new(0.0, 0.0),
        mouse_down: false,
        last_touch: None,
        last: now,
        next_frame: now,
        last_draw: now - SLOW,
        full_ms: 0.0,
        ready_seen: 0,
        stats: std::env::var_os("GUNESSISTEMI_OLCUM").map(|_| (now, 0, Duration::ZERO)),
    };
    if let Err(e) = event_loop.run_app(&mut app) {
        eprintln!("gunessistemi: {e}");
    }
}
