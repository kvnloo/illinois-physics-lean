//! Illinois Physics in Lean: three deterministic films (1920x1080, 30 fps) rendered from one crate.
//! FILM=lean | godel | physlib picks the film. Every number on screen is read from
//! docs/data/paper-data.json at compile time and asserted in check_data().
use fframes::{AudioMap, Color, Duration, EncoderOptions, FFramesContext, Frame, RenderOptions, Scenes, Svgr, Video, cli};
use fframes_skia_renderer::cli::SkiaRenderers;
use serde_json::Value;
use std::sync::LazyLock;

mod kit;
mod film1;
mod film2;
mod film3;
mod data;

fframes::include_media_dir!(pub struct Media, "media");

const FPS: usize = 30;

#[derive(Debug)]
struct Shot { name: &'static str, frames: usize }
impl fframes::Scene for Shot {
    fn name(&self) -> &'static str { self.name }
    fn duration(&self) -> Duration<'_> { Duration::Frames(self.frames) }
    fn render_frame<'a>(&'a self, _: Frame, _: &FFramesContext<'a, '_>) -> Svgr<'a> { Svgr::empty() }
}
fn shots(sc: Vec<(&'static str, f32, f32)>) -> Vec<Shot> {
    let f = |t: f32| (t * FPS as f32).round() as usize;
    sc.iter().map(|(n, a, b)| Shot { name: n, frames: f(*b) - f(*a) }).collect()
}

macro_rules! film {
    ($ty:ident, $mod:ident, $cell:ident) => {
        static $cell: LazyLock<Vec<Shot>> = LazyLock::new(|| {
            let mut v: Vec<(&'static str, f32, f32)> = $mod::scenes().iter().map(|s| (s.name, s.a, s.b)).collect();
            if let Some(l) = v.last_mut() { l.2 = $mod::total(); }
            shots(v)
        });
        struct $ty;
        impl Video for $ty {
            const FPS: usize = FPS;
            const WIDTH: usize = 1920;
            const HEIGHT: usize = 1080;
            const BACKGROUND_COLOR: Color = Color::WHITE;
            fn duration(&self) -> Duration<'_> { Duration::Frames($cell.iter().map(|s| s.frames).sum()) }
            fn audio(&self) -> AudioMap<'_> { AudioMap::none() }
            fn define_scenes(&self) -> Scenes<'_> { Scenes::from($cell.iter().map(|s| s as &dyn fframes::Scene).collect::<Vec<_>>()) }
            fn render_frame<'a>(&'a self, f: Frame, _: &FFramesContext<'a, '_>) -> Svgr<'a> {
                let t = f.global_index as f32 / FPS as f32;
                let body = $mod::draw(t);
                fframes::svgr!(<svg width="1920" height="1080">{body}</svg>)
            }
        }
    };
}
film!(Film1, film1, SH1);
film!(Film2, film2, SH2);
film!(Film3, film3, SH3);

static _DATA: LazyLock<Value> = LazyLock::new(data::load);

fn run<V: Video + Send + Sync + 'static>(v: &V) -> std::process::ExitCode {
    let media = Media::new().expect("media");
    cli::new(v, RenderOptions {
        media: Some(&media),
        default_font: kit::REG,
        video_encoder_options: EncoderOptions {
            preferred_encoder: Some("ffv1"),
            pixel_format: fframes::AVPixelFormat::AV_PIX_FMT_BGR0,
            color_matrix: fframes::YuvMatrix::Bt709,
            ..Default::default()
        },
        ..Default::default()
    })
    .renderers(SkiaRenderers {
        default: Some(cli::Renderer::SkiaCpu),
        pipeline: fframes_skia_renderer::SkiaPipelineConfig { encoder_threads: 4, ..Default::default() },
    })
    .default_output("out/master.mkv")
    .run()
}

fn main() -> std::process::ExitCode {
    data::check();
    match std::env::var("FILM").unwrap_or_default().as_str() {
        "lean" => run(&Film1),
        "godel" => run(&Film2),
        "physlib" => run(&Film3),
        o => { eprintln!("set FILM=lean|godel|physlib (got {o:?})"); std::process::ExitCode::from(2) }
    }
}
