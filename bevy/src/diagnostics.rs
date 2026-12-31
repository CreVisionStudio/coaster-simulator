use bevy::{
    prelude::*,
    render::{
        Render, RenderApp, RenderSystems,
        render_resource::{CachedPipelineState, PipelineCache, TextureFormat},
        view::{
            ExtractedWindow,
            screenshot::{Screenshot, ScreenshotCaptured},
        },
    },
};
use std::{
    fs::File,
    io::{self, Write},
    process::Command,
    time::{SystemTime, UNIX_EPOCH},
};

const LOGGED: &str = "COASTER_LOGGED";

fn supervise(mut command: Command, mut file: File) -> io::Result<i32> {
    let _ = writeln!(file, "Mochi Coaster startup, unix seconds {}", timestamp());
    let status = command
        .env(LOGGED, "1")
        .stdout(file.try_clone()?)
        .stderr(file.try_clone()?)
        .status();
    match status {
        Ok(status) => {
            let code = status.code().unwrap_or(1);
            let _ = writeln!(file, "Exit: {status} ({code}, 0x{:08X})", code as u32);
            Ok(code)
        }
        Err(err) => {
            let _ = writeln!(file, "Launch failed: {err}");
            Err(err)
        }
    }
}

fn timestamp() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap_or_default()
        .as_secs()
}

// A separate process can record even an access violation in the GPU driver.
// Both streams go straight to disk, without a pipe or a Rust panic hook.
pub fn start() {
    if std::env::var_os(LOGGED).is_some()
        || (!cfg!(windows) && std::env::var_os("COASTER_LOG_DIRECT").is_none())
    {
        return;
    }
    let result = (|| -> io::Result<i32> {
        let mut command = Command::new(std::env::current_exe()?);
        command.args(std::env::args_os().skip(1));
        let path = std::env::temp_dir().join(format!(
            "MochiCoaster-{}-{}.log",
            timestamp(),
            std::process::id()
        ));
        let file = File::create_new(&path)?;
        eprintln!("Loading Mochi Coaster Operator. Log: {}", path.display());
        supervise(command, file)
    })();
    match result {
        Ok(code) => std::process::exit(code),
        Err(err) => eprintln!("Could not start with logging: {err}. Continuing in this process."),
    }
}

pub fn install(app: &mut App) {
    let probe = std::env::var_os("COASTER_DIAGNOSTICS").is_some();
    if !cfg!(windows) && !probe {
        return;
    }
    app.sub_app_mut(RenderApp).add_systems(
        Render,
        (
            before_draw
                .after(RenderSystems::Prepare)
                .before(RenderSystems::Render),
            after_draw
                .after(RenderSystems::Render)
                .before(RenderSystems::Cleanup),
        ),
    );
    // No screen capture outside the game. Limit readback to diagnosis
    // mode or the affected Windows adapters, never to every frame.
    app.insert_resource(ProbeState {
        full: std::env::var("COASTER_DIAGNOSTICS").as_deref() == Ok("full"),
        ..default()
    })
    .add_systems(Last, probe_targets.run_if(run_probe(probe)));
}

fn run_probe(forced: bool) -> impl FnMut(Res<bevy::render::renderer::RenderAdapterInfo>) -> bool {
    let mut enabled = None;
    move |info| {
        *enabled.get_or_insert_with(|| {
            forced || (cfg!(windows) && crate::render::intel_uhd(info.vendor, &info.name))
        })
    }
}

fn before_draw(windows: Query<&ExtractedWindow>, cache: Res<PipelineCache>, mut frame: Local<u64>) {
    *frame += 1;
    if matches!(*frame, 1 | 2 | 8 | 10 | 60 | 300) {
        use bevy::shader::ShaderCacheError;
        let mut errors = 0;
        let mut retrying = 0;
        for pipeline in cache.pipelines() {
            match &pipeline.state {
                CachedPipelineState::Err(
                    ShaderCacheError::ShaderNotLoaded(_)
                    | ShaderCacheError::ShaderImportNotYetAvailable,
                ) => retrying += 1,
                CachedPipelineState::Err(_) => errors += 1,
                _ => {}
            }
        }
        eprintln!(
            "Render {}: windows={} pending={} retrying={retrying} errors={errors}",
            *frame,
            windows.iter().count(),
            cache.waiting_pipelines().count()
        );
        for w in &windows {
            eprintln!(
                "Surface: {}x{} {:?} {:?} acquired={}",
                w.physical_width,
                w.physical_height,
                w.swap_chain_texture_format,
                w.present_mode,
                w.swap_chain_texture.is_some()
            );
        }
    }
}

fn after_draw(windows: Query<&ExtractedWindow>, mut frame: Local<u64>) {
    *frame += 1;
    if matches!(*frame, 1 | 2 | 8 | 10 | 60 | 300) {
        // Bevy takes the surface texture on present. This does not prove
        // that the desktop compositor displayed the submitted image.
        eprintln!(
            "Render {} returned: remaining surface textures={}",
            *frame,
            windows
                .iter()
                .filter(|w| w.swap_chain_texture.is_some())
                .count()
        );
    }
}

// A healthy scene alone cannot rule out a black composited window.
#[derive(Resource, Default)]
struct ProbeState {
    healthy: [bool; 2],
    full: bool,
}

impl ProbeState {
    fn record(&mut self, target: usize, pixels: usize, lit: usize, peak: u8, uniform: bool) {
        self.healthy[target] = pixels > 0 && lit > pixels / 2 && peak >= 64 && !uniform;
    }

    fn retry(&self) -> bool {
        self.full || !self.healthy.iter().all(|ok| *ok)
    }
}

fn probe_targets(
    state: Res<ProbeState>,
    mut commands: Commands,
    target: Option<Res<crate::render::SceneTarget>>,
    mut frame: Local<u32>,
) {
    if *frame >= 60 {
        return;
    }
    *frame += 1;
    if *frame == 60 && !state.retry() {
        eprintln!("Probe 60: skipped after nonuniform scene and window at 8");
        return;
    }
    if !matches!(*frame, 8 | 60) {
        return;
    }
    let Some(target) = target else {
        return;
    };
    let n = *frame;
    eprintln!("Probe {n}: requested scene and window");
    for (slot, (name, shot)) in [
        ("scene", Screenshot::image(target.image.clone())),
        ("window", Screenshot::primary_window()),
    ]
    .into_iter()
    .enumerate()
    {
        commands
            .spawn(shot)
            .observe(move |event: On<ScreenshotCaptured>, mut state: ResMut<ProbeState>| {
                let image = &event.image;
                let format = image.texture_descriptor.format;
                let size = image.size();
                if matches!(
                    format,
                    TextureFormat::Bgra8UnormSrgb
                        | TextureFormat::Bgra8Unorm
                        | TextureFormat::Rgba8UnormSrgb
                        | TextureFormat::Rgba8Unorm
                ) && let Some(bytes) = image.data.as_deref()
                    && bytes.len() == size.x as usize * size.y as usize * 4
                {
                    let (lit, peak) = rgb_stats(bytes);
                    let uniform = bytes.chunks_exact(4).all(|p| p[..3] == bytes[..3]);
                    if n == 8 {
                        state.record(slot, bytes.len() / 4, lit, peak, uniform);
                    }
                    eprintln!("Probe {n} {name}: {size:?} {format:?} nonblack={lit} peak={peak} uniform={uniform}");
                } else {
                    eprintln!("Probe {n} {name}: {size:?} {format:?} unsupported pixel layout");
                }
            });
    }
}

fn rgb_stats(data: &[u8]) -> (usize, u8) {
    data.chunks_exact(4).fold((0, 0), |(count, peak), p| {
        let value = p[0].max(p[1]).max(p[2]);
        (count + usize::from(value != 0), peak.max(value))
    })
}

#[test]
fn ignores_alpha_when_checking_for_black() {
    assert_eq!(rgb_stats(&[0, 0, 0, 255, 0, 0, 0, 0]), (0, 0));
    assert_eq!(rgb_stats(&[0, 0, 1, 0, 5, 32, 0, 255]), (2, 32));
}

#[test]
fn log_includes_both_streams_and_failure_status() {
    let path =
        std::env::temp_dir().join(format!("test-log-{}-{}", timestamp(), std::process::id()));
    let mut command = if cfg!(windows) {
        Command::new("cmd.exe")
    } else {
        Command::new("sh")
    };
    if cfg!(windows) {
        command.args([
            "/d",
            "/c",
            "echo output & echo error-stream 1>&2 & exit /b 7",
        ]);
    } else {
        command.args(["-c", "echo output; echo error-stream >&2; exit 7"]);
    }
    assert_eq!(
        supervise(command, File::create_new(&path).unwrap()).unwrap(),
        7
    );
    let log = std::fs::read_to_string(&path).unwrap();
    std::fs::remove_file(path).unwrap();
    for expected in ["output", "error-stream", "0x00000007"] {
        assert!(log.contains(expected), "{log}");
    }
}

// The purchase runs just after sample floor(n/2). Include delayed render
// work in the next few updates, before the overall FPS calculation sorts them.
pub fn switch_window(samples: &[f64]) -> &[f64] {
    let start = samples.len() / 2;
    &samples[start..(start + 10).min(samples.len())]
}

#[test]
fn switch_window_excludes_pre_purchase_and_late_stalls() {
    let samples: Vec<_> = (1..=30).map(f64::from).collect();
    assert_eq!(switch_window(&samples), &samples[15..25]);
    assert_eq!(switch_window(&samples[..5]), &[3., 4., 5.]);
    assert_eq!(switch_window(&samples[..1]), &[1.]);
}

#[test]
fn retry_readback_until_both_targets_have_content() {
    let mut state = ProbeState::default();
    assert!(state.retry());
    for slot in [1, 0] {
        state.record(slot, 100, 100, 180, false);
        assert!(state.retry());
        for (lit, peak, uniform) in [
            (0, 0, true),
            (100, 255, true),
            (100, 5, false),
            (25, 255, false),
        ] {
            state.record(1 - slot, 100, lit, peak, uniform);
            assert!(state.retry());
        }
        state.record(1 - slot, 100, 95, 200, false);
        assert!(!state.retry());
        state.full = true;
        assert!(state.retry());
        state = ProbeState::default();
    }
}
