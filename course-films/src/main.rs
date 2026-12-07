//! Illinois Physics in Lean: five deterministic course films (1920x1080, 30 fps), one crate.
//! FILM=path|ch1|ch2|ch3|break picks the film. Every number on screen is checked against data/paper-data.json.
use fframes::{AudioMap, Color, Duration, EncoderOptions, FFramesContext, Frame, RenderOptions, Scenes, Svgr, Video, cli};
use fframes_skia_renderer::cli::SkiaRenderers;

mod data;
mod films;
mod kit;
mod lessons;

fframes::include_media_dir!(pub struct Media, "media");

const FPS: usize = 30;

#[derive(Debug)]
struct Shot { name: &'static str, frames: usize }
impl fframes::Scene for Shot {
    fn name(&self) -> &'static str { self.name }
    fn duration(&self) -> Duration<'_> { Duration::Frames(self.frames) }
    fn render_frame<'a>(&'a self, _: Frame, _: &FFramesContext<'a, '_>) -> Svgr<'a> { Svgr::empty() }
}

struct Course { film: usize, shots: Vec<Shot> }
impl Course {
    fn new(film: usize) -> Self {
        let f = |t: f32| (t * FPS as f32).round() as usize;
        let shots = films::scenes(film).iter().map(|s| Shot { name: s.name, frames: f(s.b) - f(s.a) }).collect();
        Course { film, shots }
    }
}
impl Video for Course {
    const FPS: usize = FPS;
    const WIDTH: usize = 1920;
    const HEIGHT: usize = 1080;
    const BACKGROUND_COLOR: Color = Color::WHITE;
    fn duration(&self) -> Duration<'_> { Duration::Frames(self.shots.iter().map(|s| s.frames).sum()) }
    fn audio(&self) -> AudioMap<'_> { AudioMap::none() }
    fn define_scenes(&self) -> Scenes<'_> { Scenes::from(self.shots.iter().map(|s| s as &dyn fframes::Scene).collect::<Vec<_>>()) }
    fn render_frame<'a>(&'a self, f: Frame, _: &FFramesContext<'a, '_>) -> Svgr<'a> {
        let t = f.global_index as f32 / FPS as f32;
        let body = films::draw(self.film, t);
        fframes::svgr!(<svg width="1920" height="1080">{body}</svg>)
    }
}

fn main() -> std::process::ExitCode {
    data::check();
    let name = std::env::var("FILM").unwrap_or_default();
    let Some(film) = films::IDS.iter().position(|i| *i == name) else {
        eprintln!("set FILM=path|ch1|ch2|ch3|break (got {name:?})");
        return std::process::ExitCode::from(2);
    };
    let v = Course::new(film);
    let media = Media::new().expect("media");
    cli::new(&v, RenderOptions {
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
