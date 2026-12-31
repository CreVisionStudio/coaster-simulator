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
    #[cfg(not(target_os = "android"))]
    if std::env::args_os().any(|arg| arg == "--benchmark") {
        std::process::exit(benchmark().unwrap_or_else(|err| {
            eprintln!("Benchmark failed: {err}");
            1
        }));
    }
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

#[derive(Resource)]
pub struct Benchmark {
    pub frames: u32,
    pub warmup: u32,
    pub log_frames: bool,
    pub switch: bool,
}

impl Benchmark {
    fn sample(&self, frame: u32) -> bool {
        let Some(index) = frame.checked_sub(self.warmup) else {
            return false;
        };
        // Include both endpoints and cap intermediate reports on long runs.
        index <= self.frames
            && (index == self.frames || index.is_multiple_of(self.frames.div_ceil(10)))
    }
}

fn resource_counts(
    config: Res<Benchmark>,
    mut frame: Local<u32>,
    entities: &bevy::ecs::entity::Entities,
    meshes: Res<Assets<Mesh>>,
    materials: Res<Assets<StandardMaterial>>,
    images: Res<Assets<Image>>,
) {
    *frame += 1;
    if config.sample(*frame) {
        println!(
            "BENCH_RESOURCES sample={} entities={} meshes={} materials={} images={}",
            *frame - config.warmup,
            entities.count_spawned(),
            meshes.len(),
            materials.len(),
            images.len()
        );
    }
}

#[test]
fn resource_samples_cover_both_endpoints_and_stay_bounded() {
    for frames in [1, 9, 10, 11, 100, 1800, 1_000_000] {
        let config = Benchmark {
            frames,
            warmup: 5,
            log_frames: false,
            switch: false,
        };
        let samples: Vec<_> = (1..=frames + 6).filter(|&i| config.sample(i)).collect();
        assert_eq!(samples.first(), Some(&5));
        assert_eq!(samples.last(), Some(&(frames + 5)));
        assert!(samples.len() <= 11);
    }
    assert!(report_line("BENCH_RESOURCES sample=0 entities=123"));
}

pub fn install(app: &mut App) {
    if let Ok(n) = std::env::var("COASTER_BENCH") {
        app.insert_resource(Benchmark {
            frames: n.parse::<u32>().unwrap_or(60).clamp(1, 1_000_000),
            warmup: std::env::var("COASTER_WARMUP")
                .ok()
                .and_then(|v| v.parse::<u32>().ok())
                .unwrap_or(5)
                .clamp(1, 100_000),
            log_frames: std::env::var_os("COASTER_FRAME_LOG").is_some(),
            switch: std::env::var_os("COASTER_BENCH_SWITCH").is_some(),
        })
        .add_systems(Last, resource_counts.before(crate::verify));
    }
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

// Keep benchmark settings in child processes so a later normal launch
// cannot inherit a scripted purchase or the save-disabled test mode.
#[cfg(not(target_os = "android"))]
fn benchmark() -> io::Result<i32> {
    use std::io::{Read, Seek};
    let exe = std::env::current_exe()?;
    let stamp = format!("{}-{}", timestamp(), std::process::id());
    let report = std::env::current_dir()?.join(format!("MochiBenchmark-{stamp}.txt"));
    let mut output = File::create_new(&report)?;
    println!("Benchmark report: {}", report.display());
    for scenario in ["ride", "purchase"] {
        let mut cmd = Command::new(&exe);
        for (name, _) in std::env::vars_os() {
            if name
                .to_string_lossy()
                .to_ascii_uppercase()
                .starts_with("CHECK_")
            {
                cmd.env_remove(name);
            }
        }
        cmd.env("COASTER_SHOT", "benchmark.png")
            .env("COASTER_QUALITY", "high")
            .env_remove("COASTER_SCALE")
            .env_remove("COASTER_NO_PEOPLE")
            .env_remove("COASTER_FRAME_LOG")
            .env_remove("COASTER_BENCH_SWITCH")
            .env(
                "COASTER_BENCH",
                std::env::var("COASTER_BENCH").unwrap_or_else(|_| "1800".into()),
            )
            .env(
                "COASTER_WARMUP",
                std::env::var("COASTER_WARMUP").unwrap_or_else(|_| "120".into()),
            );
        if scenario == "ride" {
            cmd.env("CHECK_RIDE", "1");
        } else {
            cmd.env("CHECK_PURCHASE", "1")
                .env("COASTER_BENCH_SWITCH", "1");
        }
        let log = std::env::temp_dir().join(format!("MochiCoaster-{stamp}-{scenario}.log"));
        println!("Running {scenario}. Log: {}", log.display());
        writeln!(output, "[{scenario}] quality=high")?;
        let mut file = File::options()
            .read(true)
            .write(true)
            .create_new(true)
            .open(log)?;
        let code = supervise(cmd, file.try_clone()?)?;
        file.rewind()?;
        let mut bytes = Vec::new();
        file.read_to_end(&mut bytes)?;
        let log = String::from_utf8_lossy(&bytes);
        for line in log.lines().filter(|line| report_line(line)) {
            writeln!(output, "{line}")?;
        }
        if code != 0 || !complete(&log, scenario == "purchase") {
            writeln!(output, "INCOMPLETE exit={code}")?;
            eprintln!("Benchmark stopped before both measurements completed.");
            return Ok(if code == 0 { 1 } else { code });
        }
    }
    writeln!(output, "COMPLETE")?;
    println!("Benchmark finished: {}", report.display());
    Ok(0)
}

fn report_line(line: &str) -> bool {
    [
        "BENCH_DEVICE ",
        "BENCH_RESOURCES ",
        "Startup: showing window ",
        "Startup: renderer frames=",
        "BENCH ",
        "SWITCH ",
        "SWITCH_WINDOW ",
    ]
    .iter()
    .any(|prefix| line.starts_with(prefix))
}

fn complete(log: &str, purchase: bool) -> bool {
    let saw = |prefix: &str| log.lines().any(|line| line.starts_with(prefix));
    saw("BENCH frames=") && (!purchase || (saw("SWITCH after=") && saw("SWITCH_WINDOW frames=")))
}

#[test]
fn benchmark_requires_purchase_and_omits_paths() {
    let partial = "BENCH frames=12 fps=60\n";
    assert!(complete(partial, false));
    assert!(!complete(partial, true));
    assert!(!complete("Exit: 0", false));
    assert!(complete(
        &format!("{partial}SWITCH after=6\nSWITCH_WINDOW frames=6"),
        true
    ));
    assert!(!report_line("Save Busy at C:/Users/example"));
    assert!(report_line("BENCH_DEVICE gpu=example"));
}
