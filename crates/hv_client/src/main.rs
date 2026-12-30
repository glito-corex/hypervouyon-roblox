//! Point d'entrée du client : construit une scène de départ et ouvre la fenêtre.

use hv_modele::{Classe, Color3, Erreur, Monde, Part, Vector3};

fn main() -> Result<(), Erreur> {
    hv_rendu::lancer(scene_de_depart()?);
    Ok(())
}

fn scene_de_depart() -> Result<Monde, Erreur> {
    let mut monde = Monde::new();
    let workspace = monde.workspace();

    // (position, taille, couleur)
    let parts = [
        ([0.0, -0.5, 0.0], [40.0, 1.0, 40.0], [0.3, 0.55, 0.25]),
        ([-6.0, 2.0, 0.0], [4.0, 4.0, 4.0], [0.8, 0.2, 0.2]),
        ([2.0, 1.0, 4.0], [6.0, 2.0, 2.0], [0.15, 0.4, 0.85]),
        ([7.0, 4.0, -5.0], [2.0, 8.0, 2.0], [0.95, 0.75, 0.15]),
    ];

    for ([x, y, z], [sx, sy, sz], [r, g, b]) in parts {
        let part = monde.creer(Classe::Part(Part {
            position: Vector3::new(x, y, z),
            size: Vector3::new(sx, sy, sz),
            color: Color3 { r, g, b },
            anchored: true,
        }))?;
        monde.definir_parent(part, Some(workspace))?;
    }

    Ok(monde)
}
