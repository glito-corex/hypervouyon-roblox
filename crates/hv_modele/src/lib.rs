//! Modèle d'objets : la hiérarchie d'`Instance` du client.
//! Ce crate ne dépend ni de Bevy ni de Luau.

use std::fmt;

/// Référence vers une instance. La génération évite qu'une ancienne
/// référence désigne un objet créé plus tard au même emplacement.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct Id {
    index: usize,
    generation: u32,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Vector3 {
    pub x: f32,
    pub y: f32,
    pub z: f32,
}

impl Vector3 {
    pub const fn new(x: f32, y: f32, z: f32) -> Self {
        Self { x, y, z }
    }
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Color3 {
    pub r: f32,
    pub g: f32,
    pub b: f32,
}

/// Propriétés d'une `Part`.
#[derive(Debug, Clone, PartialEq)]
pub struct Part {
    pub position: Vector3,
    pub size: Vector3,
    pub color: Color3,
    pub anchored: bool,
}

impl Default for Part {
    fn default() -> Self {
        Self {
            position: Vector3::new(0.0, 0.0, 0.0),
            size: Vector3::new(4.0, 1.2, 2.0),
            color: Color3 {
                r: 0.64,
                g: 0.64,
                b: 0.65,
            },
            anchored: false,
        }
    }
}

#[derive(Debug, Clone, PartialEq)]
pub enum Classe {
    DataModel,
    Workspace,
    Players,
    Folder,
    Model,
    Part(Part),
}

impl Classe {
    /// Nom de la classe tel que les scripts le verront (`ClassName`).
    pub fn nom(&self) -> &'static str {
        match self {
            Classe::DataModel => "DataModel",
            Classe::Workspace => "Workspace",
            Classe::Players => "Players",
            Classe::Folder => "Folder",
            Classe::Model => "Model",
            Classe::Part(_) => "Part",
        }
    }

    /// Un service est unique, et ne peut être ni déplacé ni détruit.
    fn est_service(&self) -> bool {
        matches!(
            self,
            Classe::DataModel | Classe::Workspace | Classe::Players
        )
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Erreur {
    InstanceDetruite,
    ServiceProtege,
    Cycle,
}

impl fmt::Display for Erreur {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            Erreur::InstanceDetruite => "l'instance a été détruite",
            Erreur::ServiceProtege => "un service ne peut pas être créé, déplacé ou détruit",
            Erreur::Cycle => "une instance ne peut pas devenir son propre descendant",
        })
    }
}

impl std::error::Error for Erreur {}

#[derive(Debug)]
pub struct Instance {
    pub nom: String,
    pub classe: Classe,
    parent: Option<Id>,
    enfants: Vec<Id>,
}

impl Instance {
    pub fn parent(&self) -> Option<Id> {
        self.parent
    }

    pub fn enfants(&self) -> &[Id] {
        &self.enfants
    }
}

#[derive(Debug)]
struct Case {
    generation: u32,
    instance: Option<Instance>,
}

/// Contient toutes les instances d'un monde.
#[derive(Debug)]
pub struct Monde {
    cases: Vec<Case>,
    libres: Vec<usize>,
    racine: Id,
    workspace: Id,
    players: Id,
}

impl Default for Monde {
    fn default() -> Self {
        Self::new()
    }
}

impl Monde {
    /// Crée un monde avec ses services : `game`, `Workspace` et `Players`.
    pub fn new() -> Self {
        let vide = Id {
            index: 0,
            generation: 0,
        };
        let mut monde = Self {
            cases: Vec::new(),
            libres: Vec::new(),
            racine: vide,
            workspace: vide,
            players: vide,
        };
        monde.racine = monde.allouer(Classe::DataModel, "game");
        monde.workspace = monde.allouer(Classe::Workspace, "Workspace");
        monde.players = monde.allouer(Classe::Players, "Players");
        monde.rattacher(monde.workspace, Some(monde.racine));
        monde.rattacher(monde.players, Some(monde.racine));
        monde
    }

    pub fn racine(&self) -> Id {
        self.racine
    }

    pub fn workspace(&self) -> Id {
        self.workspace
    }

    pub fn players(&self) -> Id {
        self.players
    }

    /// Équivalent de `Instance.new` : l'objet n'a pas encore de parent.
    pub fn creer(&mut self, classe: Classe) -> Result<Id, Erreur> {
        if classe.est_service() {
            return Err(Erreur::ServiceProtege);
        }
        let nom = classe.nom();
        Ok(self.allouer(classe, nom))
    }

    pub fn get(&self, id: Id) -> Option<&Instance> {
        self.cases
            .get(id.index)
            .filter(|c| c.generation == id.generation)?
            .instance
            .as_ref()
    }

    pub fn get_mut(&mut self, id: Id) -> Option<&mut Instance> {
        self.cases
            .get_mut(id.index)
            .filter(|c| c.generation == id.generation)?
            .instance
            .as_mut()
    }

    /// Change le parent d'une instance (`objet.Parent = ...`).
    pub fn definir_parent(&mut self, id: Id, parent: Option<Id>) -> Result<(), Erreur> {
        let instance = self.get(id).ok_or(Erreur::InstanceDetruite)?;
        if instance.classe.est_service() {
            return Err(Erreur::ServiceProtege);
        }
        // On remonte depuis le futur parent pour refuser les cycles.
        let mut courant = parent;
        while let Some(c) = courant {
            if c == id {
                return Err(Erreur::Cycle);
            }
            courant = self.get(c).ok_or(Erreur::InstanceDetruite)?.parent;
        }
        self.rattacher(id, parent);
        Ok(())
    }

    /// Détruit une instance et tous ses descendants.
    pub fn detruire(&mut self, id: Id) -> Result<(), Erreur> {
        let instance = self.get(id).ok_or(Erreur::InstanceDetruite)?;
        if instance.classe.est_service() {
            return Err(Erreur::ServiceProtege);
        }
        self.rattacher(id, None);
        let mut a_detruire = vec![id];
        while let Some(courant) = a_detruire.pop() {
            let case = &mut self.cases[courant.index];
            if let Some(instance) = case.instance.take() {
                a_detruire.extend(instance.enfants);
                case.generation += 1;
                self.libres.push(courant.index);
            }
        }
        Ok(())
    }

    /// Équivalent de `FindFirstChild`.
    pub fn premier_enfant(&self, id: Id, nom: &str) -> Option<Id> {
        self.get(id)?
            .enfants
            .iter()
            .copied()
            .find(|&e| self.get(e).is_some_and(|i| i.nom == nom))
    }

    /// Toutes les `Part` descendantes du `Workspace`, les seules à être visibles.
    pub fn parts_du_workspace(&self) -> Vec<(Id, &Part)> {
        let mut parts = Vec::new();
        let mut a_visiter = vec![self.workspace];
        while let Some(id) = a_visiter.pop() {
            let Some(instance) = self.get(id) else {
                continue;
            };
            if let Classe::Part(part) = &instance.classe {
                parts.push((id, part));
            }
            a_visiter.extend(&instance.enfants);
        }
        parts
    }

    fn allouer(&mut self, classe: Classe, nom: &str) -> Id {
        let instance = Instance {
            nom: nom.to_string(),
            classe,
            parent: None,
            enfants: Vec::new(),
        };
        if let Some(index) = self.libres.pop() {
            let case = &mut self.cases[index];
            case.instance = Some(instance);
            Id {
                index,
                generation: case.generation,
            }
        } else {
            self.cases.push(Case {
                generation: 0,
                instance: Some(instance),
            });
            Id {
                index: self.cases.len() - 1,
                generation: 0,
            }
        }
    }

    /// Met à jour les deux côtés du lien. Les vérifications sont faites avant.
    fn rattacher(&mut self, id: Id, parent: Option<Id>) {
        let Some(ancien) = self.get(id).map(|i| i.parent) else {
            return;
        };
        if ancien == parent {
            return;
        }
        if let Some(a) = ancien.and_then(|a| self.get_mut(a)) {
            a.enfants.retain(|&e| e != id);
        }
        if let Some(p) = parent.and_then(|p| self.get_mut(p)) {
            p.enfants.push(id);
        }
        if let Some(i) = self.get_mut(id) {
            i.parent = parent;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn les_services_existent_et_sont_proteges() {
        let mut m = Monde::new();
        assert_eq!(
            m.premier_enfant(m.racine(), "Workspace"),
            Some(m.workspace())
        );
        assert_eq!(m.detruire(m.workspace()), Err(Erreur::ServiceProtege));
        assert_eq!(
            m.definir_parent(m.players(), None),
            Err(Erreur::ServiceProtege)
        );
        assert_eq!(m.creer(Classe::Workspace), Err(Erreur::ServiceProtege));
    }

    #[test]
    fn les_cycles_sont_refuses() {
        let mut m = Monde::new();
        let a = m.creer(Classe::Model).unwrap();
        let b = m.creer(Classe::Folder).unwrap();
        m.definir_parent(b, Some(a)).unwrap();
        assert_eq!(m.definir_parent(a, Some(b)), Err(Erreur::Cycle));
        assert_eq!(m.definir_parent(a, Some(a)), Err(Erreur::Cycle));
    }

    #[test]
    fn detruire_supprime_les_descendants() {
        let mut m = Monde::new();
        let modele = m.creer(Classe::Model).unwrap();
        let part = m.creer(Classe::Part(Part::default())).unwrap();
        m.definir_parent(modele, Some(m.workspace())).unwrap();
        m.definir_parent(part, Some(modele)).unwrap();

        m.detruire(modele).unwrap();
        assert!(m.get(part).is_none());
        assert!(m.get(m.workspace()).unwrap().enfants().is_empty());

        // La place libérée est réutilisée sans réveiller l'ancienne référence.
        let nouveau = m.creer(Classe::Folder).unwrap();
        assert!(m.get(nouveau).is_some());
        assert!(m.get(part).is_none());
        assert!(m.get(modele).is_none());
    }

    #[test]
    fn seules_les_parts_du_workspace_sont_visibles() {
        let mut m = Monde::new();
        let modele = m.creer(Classe::Model).unwrap();
        let part = m.creer(Classe::Part(Part::default())).unwrap();
        m.definir_parent(part, Some(modele)).unwrap();
        assert!(m.parts_du_workspace().is_empty());

        m.definir_parent(modele, Some(m.workspace())).unwrap();
        assert_eq!(m.parts_du_workspace().len(), 1);
        assert_eq!(m.parts_du_workspace()[0].0, part);
    }

    #[test]
    fn changer_de_parent_met_a_jour_les_deux_cotes() {
        let mut m = Monde::new();
        let dossier = m.creer(Classe::Folder).unwrap();
        let part = m.creer(Classe::Part(Part::default())).unwrap();
        m.definir_parent(part, Some(m.workspace())).unwrap();
        m.definir_parent(part, Some(dossier)).unwrap();
        assert!(m.get(m.workspace()).unwrap().enfants().is_empty());
        assert_eq!(m.get(dossier).unwrap().enfants(), &[part]);
        assert_eq!(m.get(part).unwrap().parent(), Some(dossier));
    }
}
