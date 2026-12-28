use crate::locale::text as tr;
use crate::{
    day::{Day, Place},
    hud::Face,
    ride::{Ride, State, Track},
};
use bevy::{
    prelude::*,
    render::view::screenshot::{Screenshot, ScreenshotCaptured},
};
use image::DynamicImage;
use std::{
    fs,
    path::Path,
    thread::JoinHandle,
    time::{SystemTime, UNIX_EPOCH},
};

#[derive(Resource, Default)]
pub struct Album {
    flash: Pulse,
    pub taken: [bool; 3],
    frame: [Option<DynamicImage>; 3],
    panel: Option<Entity>,
    remaining: f32,
    writer: Option<JoinHandle<()>>,
}
impl Drop for Album {
    fn drop(&mut self) {
        if let Some(thread) = self.writer.take() {
            let _ = thread.join();
        }
    }
}

fn store(dir: &Path, photo: &DynamicImage, day: u32) -> image::ImageResult<()> {
    fs::create_dir_all(dir)?;
    let stamp = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap_or_default()
        .as_millis();
    photo.save(dir.join(format!("ride-day{day}-{stamp}.png")))?;
    let mut files = vec![];
    for entry in fs::read_dir(dir)? {
        let file = entry?;
        let name = file.file_name();
        let Some((day, time)) = name
            .to_str()
            .and_then(|s| s.strip_prefix("ride-day"))
            .and_then(|s| s.strip_suffix(".png"))
            .and_then(|s| s.split_once('-'))
        else {
            continue;
        };
        if let (Ok(_), Ok(ts)) = (day.parse::<u32>(), time.parse::<u128>()) {
            files.push((ts, file.path()));
        }
    }
    files.sort();
    for (_, path) in files.iter().rev().skip(20) {
        fs::remove_file(path)?
    }
    Ok(())
}

fn receive<const TRAIN: usize>(event: On<ScreenshotCaptured>, mut album: ResMut<Album>) {
    if let Ok(frame) = event.image.clone().try_into_dynamic() {
        // Match Bevy screenshot export. Window alpha may store brightness.
        album.frame[TRAIN] = Some(DynamicImage::ImageRgb8(
            frame.thumbnail(640, frame.height()).into_rgb8(),
        ));
    }
}
pub fn update(
    mut flash: Single<&mut PointLight, With<PhotoFlash>>,
    site: Res<crate::temple::Temple>,
    second: Res<crate::second::Second>,
    mut album: ResMut<Album>,
    mut day: ResMut<Day>,
    ride: Res<Ride>,
    track: Res<Track>,
    time: Res<Time>,
    mut commands: Commands,
    mut images: ResMut<Assets<Image>>,
    font: Res<Face>,
) {
    let en = day.office.sound.english;
    flash.intensity = album.flash.step(time.delta_secs());
    if album.panel.is_some() {
        album.remaining -= time.delta_secs();
        if album.remaining <= 0.
            && let Some(id) = album.panel.take()
        {
            commands.entity(id).despawn();
        }
    }
    for (i, distance) in [ride.distance, second.distance].into_iter().enumerate() {
        if distance < track.length * 0.5 {
            album.taken[i] = false;
        }
        if i == 0 && ride.state != State::Running || i == 1 && !day.office.second {
            continue;
        }
        if !album.taken[i]
            && (0.52..0.62).contains(&(distance / track.length))
            && day
                .people
                .iter()
                .any(|g| g.second == (i == 1) && g.place == Place::Seated)
        {
            album.taken[i] = true;
            flash.intensity = album.flash.fire();
            album.frame[i] = None;
            let mut shot = commands.spawn(Screenshot::primary_window());
            if i == 0 {
                shot.observe(receive::<0>);
            } else {
                shot.observe(receive::<1>);
            }
        }
    }
    if let (Some(a), Some(t)) = (&day.annex, &site.track) {
        let u = site.ride.distance / t.length;
        if u < 0.5 {
            album.taken[2] = false
        }
        if (0.52..0.62).contains(&u)
            && !album.taken[2]
            && a.people.iter().any(|g| g.place == Place::Seated)
        {
            album.taken[2] = true;
            flash.intensity = album.flash.fire();
            album.frame[2] = None;
            commands
                .spawn(Screenshot::primary_window())
                .observe(receive::<2>);
        }
    }
    let i = if day.office.buyers > 0 {
        usize::from(day.office.second_sale)
    } else if day.annex.as_ref().is_some_and(|a| a.office.buyers > 0) {
        2
    } else {
        return;
    };
    let Some(frame) = album.frame[i].take() else {
        return;
    };
    let n = if i == 2 {
        std::mem::take(&mut day.annex.as_mut().unwrap().office.buyers)
    } else {
        std::mem::take(&mut day.office.buyers)
    };
    let name = if i == 2 {
        tr(en, "神殿トロッコ")
    } else {
        tr(en, "遺跡探検トロッコ")
    };
    let number = day.number;
    if std::env::var_os("COASTER_SHOT").is_none() {
        let copy = frame.clone();
        let previous = album.writer.take();
        album.writer = Some(std::thread::spawn(move || {
            if let Some(job) = previous {
                let _ = job.join();
            }
            let dir = crate::office::path().with_file_name("photos");
            if let Err(e) = store(&dir, &copy, number) {
                eprintln!("Photo save failed: {e}")
            }
        }));
    }
    if let Some(id) = album.panel.take() {
        commands.entity(id).despawn();
    }
    let texture = images.add(Image::from_dynamic(frame, true, default()));
    let mut panel = commands.spawn((
        Node {
            position_type: PositionType::Absolute,
            left: px(18),
            bottom: px(18),
            flex_direction: FlexDirection::Column,
            padding: UiRect::all(px(10)),
            ..default()
        },
        BackgroundColor(Color::srgb(0.12, 0.08, 0.05)),
    ));
    panel.with_children(|parent| {
        parent.spawn((
            ImageNode::new(texture),
            Node {
                width: px(320),
                height: px(180),
                ..default()
            },
        ));
        parent.spawn((
            Text::new(local_fmt!(
                en,
                "{name}　写真 {n}人が購入",
                "{name}  Photos sold to {n} guests"
            )),
            TextFont {
                font: font.0.clone().into(),
                font_size: FontSize::Px(17.),
                ..default()
            },
        ));
    });
    album.panel = Some(panel.id());
    album.remaining = 12.;
}
#[test]
fn keeps_twenty_photos() {
    let dir = std::env::temp_dir().join(format!(
        "coaster-photo-test-{}-{}",
        std::process::id(),
        SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap()
            .as_nanos()
    ));
    fs::create_dir(&dir).unwrap();
    for i in 0..20 {
        fs::write(dir.join(format!("ride-day9-{i}.png")), []).unwrap()
    }
    fs::write(dir.join("other.png"), []).unwrap();
    store(&dir, &DynamicImage::new_rgb8(640, 360), 10).unwrap();
    assert!(!dir.join("ride-day9-0.png").exists());
    assert!(dir.join("other.png").exists());
    let files: Vec<_> = fs::read_dir(&dir)
        .unwrap()
        .map(|f| f.unwrap().path())
        .collect();
    assert_eq!(files.len(), 21);
    assert!(
        files
            .iter()
            .any(|p| image::image_dimensions(p).ok() == Some((640, 360)))
    );
    for file in files {
        fs::remove_file(file).unwrap()
    }
    fs::remove_dir(dir).unwrap();
}

// The original uses a single shared tripod, even for the second ride.
#[derive(Component)]
pub struct PhotoFlash;
#[derive(Default)]
pub struct Pulse(f32);
impl Pulse {
    pub fn fire(&mut self) -> f32 {
        self.0 = 0.14;
        self.step(0.)
    }
    fn step(&mut self, dt: f32) -> f32 {
        self.0 = (self.0 - dt).max(0.);
        // Bevy expresses point light output in lumens.
        if self.0 > 0. { 650000. } else { 0. }
    }
}
pub fn setup_flash(mut commands: Commands) {
    commands.spawn((
        PhotoFlash,
        PointLight {
            color: Color::srgb(1., 0.98, 0.92),
            intensity: 0.,
            range: 16.,
            ..default()
        },
        Transform::from_xyz(6.5, 2.1, -19.4),
    ));
}
#[test]
fn flash_restarts_then_expires() {
    let mut p = Pulse::default();
    assert_eq!(p.step(0.), 0.);
    let light = p.fire();
    assert!(light > 0.);
    assert_eq!(p.step(0.13), light);
    p.fire();
    assert_eq!(p.step(0.13), light);
    assert_eq!(p.step(0.011), 0.);
    assert_eq!(p.step(1.), 0.);
}
