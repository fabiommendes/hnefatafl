use bevy::{
    prelude::*,
    render::camera,
    sprite::{MaterialMesh2dBundle, Mesh2dHandle},
};
use hnefatafl::{game::*, math::Pos};

fn main() {
    App::new()
        .add_plugins(DefaultPlugins)
        .add_systems(Startup, setup)
        .run();
}

fn setup(
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<ColorMaterial>>,
) {
    let board = Board::new();
    let camera = Camera2dBundle::default();

    commands.spawn(camera);

    // Draw square cells
    let size_cell = 40.0;
    let size_piece = size_cell * 0.33;
    let size_king = size_cell * 0.50;
    let size_gap = size_cell / 10.0;

    let color_cell = Color::hsl(90., 0.05, 0.5);
    let color_attacker = Color::hsl(30., 0.95, 0.7);
    let color_defender = Color::hsl(180., 0.95, 0.7);

    let cell_shape = Mesh2dHandle(meshes.add(Rectangle::new(size_cell, size_cell)));
    let piece_shape = Mesh2dHandle(meshes.add(Circle::new(size_piece)));
    let king_shape = Mesh2dHandle(meshes.add(RegularPolygon::new(size_king, 4)));

    let step = size_cell + size_gap;
    for (Pos { x, y }, cell) in board.iter_cells() {
        let xx = x as f32 * step;
        let yy = y as f32 * step;

        commands.spawn(MaterialMesh2dBundle {
            mesh: cell_shape.clone(),
            material: materials.add(color_cell),
            transform: Transform::from_xyz(xx, yy, 0.0),
            ..default()
        });

        match cell {
            Cell::Attacker => {
                commands.spawn(MaterialMesh2dBundle {
                    mesh: piece_shape.clone(),
                    material: materials.add(color_attacker),
                    transform: Transform::from_xyz(xx, yy, 0.0),
                    ..default()
                });
            }
            Cell::Defender => {
                commands.spawn(MaterialMesh2dBundle {
                    mesh: piece_shape.clone(),
                    material: materials.add(color_defender),
                    transform: Transform::from_xyz(xx, yy, 0.0),
                    ..default()
                });
            }
            Cell::King => {
                commands.spawn(MaterialMesh2dBundle {
                    mesh: king_shape.clone(),
                    material: materials.add(color_defender),
                    transform: Transform::from_xyz(xx, yy, 0.0),
                    ..default()
                });
            }
            _ => {}
        };
    }
}
