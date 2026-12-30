//! Point d'entrée du client. Pour l'instant : crée un monde et affiche son arbre.

use hv_modele::{Classe, Erreur, Id, Monde, Part};

fn main() -> Result<(), Erreur> {
    let mut monde = Monde::new();

    let maison = monde.creer(Classe::Model)?;
    if let Some(instance) = monde.get_mut(maison) {
        instance.nom = "Maison".to_string();
    }
    monde.definir_parent(maison, Some(monde.workspace()))?;

    let sol = monde.creer(Classe::Part(Part::default()))?;
    monde.definir_parent(sol, Some(maison))?;

    afficher(&monde, monde.racine(), 0);
    Ok(())
}

fn afficher(monde: &Monde, id: Id, niveau: usize) {
    let Some(instance) = monde.get(id) else {
        return;
    };
    let retrait = "  ".repeat(niveau);
    println!("{retrait}{} ({})", instance.nom, instance.classe.nom());
    for &enfant in instance.enfants() {
        afficher(monde, enfant, niveau + 1);
    }
}
