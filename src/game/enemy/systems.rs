use bevy::prelude::*;
use bevy::window::PrimaryWindow;
use rand::random;

use super::components::*;
use super::resources::*;
use super::{ENEMY_SIZE, ENEMY_SPEED, NUMBER_OF_ENEMIES};
use crate::events::EnemyToEnemyCollisionEvent;
use crate::game::star::components::Star;
use crate::game::star::STAR_SIZE;

pub fn spawn_enemies(
    mut commands: Commands,
    window_query: Query<&Window, With<PrimaryWindow>>,
    asset_server: Res<AssetServer>,
) {
    let window = window_query.single().unwrap();

    for _ in 0..NUMBER_OF_ENEMIES {
        let random_x = random::<f32>() * window.width();
        let random_y = random::<f32>() * window.height();

        commands.spawn((
            Transform::from_xyz(random_x, random_y, 0.0),
            Sprite {
                image: asset_server.load("sprites/smurfs/gargamel.png"),
                custom_size: Some(Vec2::splat(ENEMY_SIZE)),
                ..default()
            },
            Enemy::new(random::<f32>(), random::<f32>()),
        ));
    }
}

pub fn despawn_enemies(mut commands: Commands, enemy_query: Query<Entity, With<Enemy>>) {
    for enemy_entity in enemy_query.iter() {
        commands.entity(enemy_entity).despawn();
    }
}

pub fn enemy_movement(mut enemy_query: Query<(&mut Transform, &Enemy)>, time: Res<Time>) {
    for (mut transform, enemy) in enemy_query.iter_mut() {
        let direction = Vec3::new(enemy.direction.x, enemy.direction.y, 0.0);
        transform.translation += direction * ENEMY_SPEED * time.delta_secs();
    }
}

pub fn confine_enemy_movement(
    mut commands: Commands,
    mut enemy_query: Query<(&mut Transform, &mut Enemy)>,
    window_query: Query<&Window, With<PrimaryWindow>>,
    asset_server: Res<AssetServer>,
) {
    let window = window_query.single().unwrap();

    let half_enemy_size = ENEMY_SIZE / 2.0;
    let x_min = 0.0 + half_enemy_size;
    let x_max = window.width() - half_enemy_size;
    let y_min = 0.0 + half_enemy_size;
    let y_max = window.height() - half_enemy_size;

    for (mut transform, mut enemy) in enemy_query.iter_mut() {
        let mut translation = transform.translation;
        let mut direction_changed = false;

        // Bound the enemy x position
        if translation.x < x_min {
            translation.x = x_min;
            enemy.direction.x *= -1.0;
            direction_changed = true;
        } else if translation.x > x_max {
            translation.x = x_max;
            enemy.direction.x *= -1.0;
            direction_changed = true;
        }
        // Bound the enemy y position
        if translation.y < y_min {
            translation.y = y_min;
            enemy.direction.y *= -1.0;
            direction_changed = true;
        } else if translation.y > y_max {
            translation.y = y_max;
            enemy.direction.y *= -1.0;
            direction_changed = true;
        }

        transform.translation = translation;

        if direction_changed {
            // Randomly play one of the two sound effects.
            let sound_effect = if random::<f32>() > 0.5 {
                asset_server.load("audio/pluck_001.ogg")
            } else {
                asset_server.load("audio/pluck_002.ogg")
            };
            commands.spawn((AudioPlayer::new(sound_effect), PlaybackSettings::DESPAWN));
        }
    }
}

pub fn spawn_enemies_over_time(
    mut commands: Commands,
    window_query: Query<&Window, With<PrimaryWindow>>,
    asset_server: Res<AssetServer>,
    mut enemy_spawn_timer: ResMut<EnemySpawnTimer>,
    time: Res<Time>,
) {
    enemy_spawn_timer.timer.tick(time.delta());

    if enemy_spawn_timer.timer.finished() {
        let window = window_query.single().unwrap();

        let random_x = random::<f32>() * window.width();
        let random_y = random::<f32>() * window.height();

        commands.spawn((
            Transform::from_xyz(random_x, random_y, 0.0),
            Sprite {
                image: asset_server.load("sprites/smurfs/gargamel.png"),
                custom_size: Some(Vec2::splat(ENEMY_SIZE)),
                ..default()
            },
            Enemy::new(random::<f32>(), random::<f32>()),
        ));
    }
}

pub fn detect_enemy_enemy_collistion(
    mut collision_events: EventWriter<EnemyToEnemyCollisionEvent>,
    enemy_query: Query<(Entity, &Transform), With<Enemy>>,
) {
    let enemies: Vec<_> = enemy_query.iter().collect();

    // Check all pairs of enemies
    for i in 0..enemies.len() {
        for j in (i + 1)..enemies.len() {
            let (entity1, transform1) = enemies[i];
            let (entity2, transform2) = enemies[j];

            let enemy_radius = ENEMY_SIZE / 2.0;

            let distance = transform1.translation.distance(transform2.translation);
            let collision_distance = enemy_radius + enemy_radius;

            if distance < collision_distance {
                collision_events.write(EnemyToEnemyCollisionEvent { entity1, entity2 });
            }
        }
    }
}

pub fn handle_enemy_enemy_collisions(
    mut collision_events: EventReader<EnemyToEnemyCollisionEvent>,
    mut enemy_query: Query<(&Transform, &mut Enemy)>,
) {
    // Collect collision data first to avoid borrowing issues
    let mut collision_data = Vec::new();

    for collision in collision_events.read() {
        if let (Ok((_, _)), Ok((_, _))) = (
            enemy_query.get(collision.entity1),
            enemy_query.get(collision.entity2),
        ) {
            // Calculate collision normal (direction from entity1 to entity2)
            collision_data.push((collision.entity1, collision.entity2));
        }
    }

    // Now handle each collision
    for (entity1, entity2) in collision_data {
        // Get immutable references first to calculate new velocities
        if let (Ok((transform1, _)), Ok((transform2, _))) =
            (enemy_query.get(entity1), enemy_query.get(entity2))
        {
            let distance = transform1.translation.distance(transform2.translation);

            let enemy_radius = ENEMY_SIZE / 2.0;

            if distance < enemy_radius + enemy_radius {
                if let Ok((_, mut enemy)) = enemy_query.get_mut(entity1) {
                    enemy.direction.x *= -1.0;
                    enemy.direction.y *= -1.0;
                }
                if let Ok((_, mut enemy)) = enemy_query.get_mut(entity2) {
                    enemy.direction.x *= -1.0;
                    enemy.direction.y *= -1.0;
                }
            }
        }
    }
}

// pub fn simple_enemy_hit_enemy(mut enemy_query: Query<(&mut Transform, &mut Enemy)>) {
//     let mut combinations = enemy_query.iter_combinations_mut();
//
//     while let Some([(transform1, mut enemy1), (transform2, mut enemy2)]) = combinations.fetch_next()
//     {
//         let distance = transform1.translation.distance(transform2.translation);
//
//         let enemy_radius = ENEMY_SIZE / 2.0;
//
//         if distance < enemy_radius + enemy_radius {
//             enemy1.direction.x *= -1.0;
//             enemy1.direction.y *= -1.0;
//
//             enemy2.direction.x *= -1.0;
//             enemy2.direction.y *= -1.0;
//
//             println!("Enemy hit enemy!");
//         }
//     }
// }

pub fn enemy_hit_star(
    mut commands: Commands,
    enemy_query: Query<&Transform, With<Enemy>>,
    star_query: Query<(Entity, &Transform), With<Star>>,
    // asset_server: Res<AssetServer>,
) {
    for enemy_transform in enemy_query.iter() {
        for (star_entity, star_transform) in star_query.iter() {
            let distance = enemy_transform
                .translation
                .distance(star_transform.translation);

            if distance < ENEMY_SIZE / 2.0 + STAR_SIZE / 2.0 {
                println!("Enemy hit star!");
                // let sound_effect = asset_server.load("audio/laserLarge_000.ogg");
                // commands.spawn((Audioenemy::new(sound_effect), PlaybackSettings::DESPAWN));
                commands.entity(star_entity).despawn();
            }
        }
    }
}
