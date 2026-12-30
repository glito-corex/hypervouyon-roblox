//! Affiche avec Bevy les `Part` présentes dans le `Workspace`.
//! Le modèle reste la seule source de vérité : Bevy ne fait que le recopier.

use std::collections::{HashMap, HashSet};

use bevy::prelude::*;
use hv_modele::{Id, Monde, Part};

/// Le monde du client, partagé avec Bevy.
#[derive(Resource)]
pub struct MondeRendu(pub Monde);

/// Entité Bevy créée pour chaque `Part`, avec la dernière version affichée.
#[derive(Resource, Default)]
struct Affichees(HashMap<Id, (Entity, Part)>);

/// Cube unique de côté 1, mis à l'échelle pour chaque `Part`.
#[derive(Resource)]
struct Cube(Handle<Mesh>);

/// Ouvre la fenêtre et tourne jusqu'à sa fermeture.
pub fn lancer(monde: Monde) {
    App::new()
        .add_plugins(DefaultPlugins.set(WindowPlugin {
            primary_window: Some(Window {
                title: "Hypervouyon".to_string(),
                ..default()
            }),
            ..default()
        }))
        .insert_resource(MondeRendu(monde))
        .init_resource::<Affichees>()
        .add_systems(Startup, preparer)
        .add_systems(Update, synchroniser.run_if(resource_changed::<MondeRendu>))
        .run();
}

fn preparer(mut commands: Commands, mut meshes: ResMut<Assets<Mesh>>) {
    commands.insert_resource(Cube(meshes.add(Cuboid::new(1.0, 1.0, 1.0))));
    commands.spawn((
        Camera3d::default(),
        Transform::from_xyz(-25.0, 22.0, 35.0).looking_at(Vec3::new(0.0, 3.0, 0.0), Vec3::Y),
    ));
    commands.spawn((
        DirectionalLight {
            shadow_maps_enabled: true,
            ..default()
        },
        Transform::from_xyz(20.0, 40.0, 25.0).looking_at(Vec3::ZERO, Vec3::Y),
    ));
}

fn synchroniser(
    mut commands: Commands,
    monde: Res<MondeRendu>,
    cube: Res<Cube>,
    mut materiaux: ResMut<Assets<StandardMaterial>>,
    mut affichees: ResMut<Affichees>,
) {
    let mut presentes = HashSet::new();

    for (id, part) in monde.0.parts_du_workspace() {
        presentes.insert(id);
        let ancienne = affichees.0.get(&id);
        if ancienne.is_some_and(|(_, p)| p == part) {
            continue;
        }
        let entite = match ancienne {
            Some((entite, _)) => *entite,
            None => commands.spawn(Mesh3d(cube.0.clone())).id(),
        };
        let couleur = Color::srgb(part.color.r, part.color.g, part.color.b);
        let p = part.position;
        let s = part.size;
        commands.entity(entite).insert((
            MeshMaterial3d(materiaux.add(couleur)),
            Transform::from_xyz(p.x, p.y, p.z).with_scale(Vec3::new(s.x, s.y, s.z)),
        ));
        affichees.0.insert(id, (entite, part.clone()));
    }

    // Retire ce qui a été détruit ou sorti du Workspace.
    affichees.0.retain(|id, (entite, _)| {
        let garder = presentes.contains(id);
        if !garder {
            commands.entity(*entite).despawn();
        }
        garder
    });
}
