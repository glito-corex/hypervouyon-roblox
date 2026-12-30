# Hypervouyon

Client alternatif inspiré de Roblox, écrit en Rust. Projet indépendant, sans lien avec Roblox Corporation.

## État actuel

- `hv_modele` : hiérarchie d'objets (`game`, `Workspace`, `Players`, `Folder`, `Model`, `Part`), testée.
- `hv_client` : programme qui crée un monde et affiche son arbre dans la console.

Pas encore de 3D, de scripts Luau ni de physique.

## Commandes

```
cargo test --workspace
cargo run -p hv_client
```

Chaque envoi sur GitHub compile le projet. L'exécutable Windows est téléchargeable dans l'onglet Actions.

## Limites

La partie actuelle fonctionne uniquement en local. Aucun contournement de protection (Hyperion, authentification, serveurs) ne sera développé.
