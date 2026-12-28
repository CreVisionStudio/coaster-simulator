//! The second coaster has its own station, course and train.
use crate::{
    course::Plan,
    day::Day,
    ride::{Ride, Track},
};
use bevy::prelude::*;
pub const OFFSET: Vec3 = Vec3::new(56., 0., -20.);
pub const ASSET: &str = "data/park6.bin";
#[derive(Component)]
pub struct Station(pub usize);
#[derive(Component)]
pub struct TempleRails;
#[derive(Resource, Default)]
pub struct Temple {
    pub track: Option<Track>,
    pub ride: Ride,
}
pub fn initial_price() -> i32 {
    static QUOTE: std::sync::OnceLock<i32> = std::sync::OnceLock::new();
    *QUOTE.get_or_init(|| Plan::preset(1).bake().cost(false) + 76500)
}
pub fn rebuild(
    d: Res<Day>,
    mut site: ResMut<Temple>,
    mut last: Local<Option<Plan>>,
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
    mut images: ResMut<Assets<Image>>,
    rails: Query<Entity, With<TempleRails>>,
    station: Query<Entity, With<Station>>,
) {
    let design = d
        .editor
        .as_ref()
        .filter(|e| e.temple)
        .map(|e| &e.plan)
        .or(d.office.temple.as_ref());
    if last.as_ref() == design {
        return;
    }
    for e in &rails {
        commands.entity(e).despawn();
    }
    *last = design.cloned();
    let Some(plan) = design else {
        for e in &station {
            commands.entity(e).despawn();
        }
        *site = Temple::default();
        return;
    };
    if site.track.is_none() {
        crate::park::load(
            ASSET,
            false,
            &mut commands,
            &mut meshes,
            &mut materials,
            &mut images,
        );
        site.track = Some(Track::temple());
    }
    site.ride = Ride::default();
    let track = site.track.as_mut().unwrap();
    track.install(plan.bake());
    commands.spawn((
        TempleRails,
        Transform::from_translation(OFFSET),
        Mesh3d(meshes.add(crate::course::mesh(track, plan.steel))),
        MeshMaterial3d(materials.add(StandardMaterial {
            metallic: if plan.steel { 0.55 } else { 0.15 },
            perceptual_roughness: 0.48,
            cull_mode: None,
            ..default()
        })),
    ));
}
pub fn animate(site: Res<Temple>, mut parts: Query<(&Station, &mut Transform)>) {
    if let Some(t) = &site.track {
        let r = &site.ride;
        for (part, mut xf) in &mut parts {
            if part.0 > 0 {
                *xf = t.temple_part(part.0, r.distance, r.gate, &r.bars)
            }
        }
    }
}
