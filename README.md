# Exercices Rust & GPUI

Mon parcours personnel, organisé selon les chapitres de ma formation Obsidian. Chaque exercice a son dossier Cargo, son énoncé et son code, sans corrections ajoutées. Les chapitres 00 (accueil) et 15 (aide-mémoire) ne contiennent pas d'exercice.

## Utilisation

Depuis la racine du dépôt :

```powershell
cargo run -p c02_ex01_prix_ttc
cargo run -p c03_tp01_tri_insertion
cargo check --workspace
cargo test --workspace
```

Les chapitres 01 à 09 partagent un workspace Cargo et son cache. Les chapitres 10 à 14 sont indépendants pour ne pas télécharger GPUI ou serde lors des exercices de base. Ajouter leurs dépendances au moment de suivre le cours puis lancer `cargo run` depuis le dossier concerné.

## Exercices

| Chapitre | Exercice | État initial |
|---|---|---|
| 01 | [Exercice 01 — Premier programme](01-installation/ex01-premier-programme/) | À compléter |
| 02 | [Exercice 01 — Prix TTC](02-variables-types-fonctions/ex01-prix-ttc/) | Code existant |
| 02 | [Exercice 02 — Maximum](02-variables-types-fonctions/ex02-maximum/) | Code existant |
| 02 | [Exercice 03 — Mutabilité](02-variables-types-fonctions/ex03-mutabilite/) | Code existant |
| 03 | [TP 01 — Tri par insertion](03-boucles-tableaux-collections/tp01-tri-insertion/) | Code existant |
| 04 | [Exercice 01 — Morceau](04-structures-methodes-enums/ex01-morceau/) | À compléter |
| 05 | [Exercice 01 — Transfert de propriété](05-ownership-memoire/ex01-transfert-propriete/) | À compléter |
| 06 | [Exercice 01 — Emprunt mutable](06-borrowing-lifetimes/ex01-augmenter/) | À compléter |
| 07 | [Exercice 01 — Premier positif](07-option-result-erreurs/ex01-premier-positif/) | À compléter |
| 07 | [Exercice 02 — Saisie entière](07-option-result-erreurs/ex02-parser-entier/) | À compléter |
| 08 | [Exercice 01 — Filtrer les notes](08-traits-generiques-closures/ex01-filtrer-notes/) | À compléter |
| 09 | [TP 01 — Bibliothèque CLI](09-modules-tests/tp01-bibliotheque-cli/) | À compléter |
| 10 | [Exercice 01 — Première fenêtre GPUI](10-premiere-fenetre-gpui/ex01-fenetre/) | À compléter |
| 11 | [TP 01 — Layout GPUI](11-layout-composants-styles/tp01-layout/) | À compléter |
| 12 | [TP 01 — Compteur interactif](12-evenements-entites-etat/tp01-compteur/) | À compléter |
| 13 | [TP 01 — Sauvegarde JSON](13-persistance-architecture-async/tp01-sauvegarde-json/) | À compléter |
| 14 | [Projet final — Music Library](14-projet-final/music-library/) | À compléter |

## GitHub

Créer un dépôt GitHub vide nommé par exemple `rust-exercices`, puis depuis ce dossier :

```powershell
git init -b main
git add .
git commit -m "Initialisation du parcours Rust et GPUI"
git remote add origin https://github.com/arkf0rest/rust-exercices.git
git push -u origin main
```

Adapter l'URL au nom réel du dépôt. Après un exercice :

```powershell
git add .
git commit -m "Chapitre 04 : exercice Morceau"
git push
```

Le dossier `target/` est ignoré, mais les `Cargo.lock` sont conservés. GitHub Actions compile et lance les tests des chapitres 01–09 ; les projets GPUI et JSON indépendants ne sont pas inclus. Les fichiers à compléter contiennent des TODO : leur compilation seule ne valide pas l'exercice.

## Ajouter un exercice

Créer un projet dans le dossier du chapitre (par exemple `cargo new --vcs none 02-variables-types-fonctions/ex04-signe`), donner au package un nom unique dans son Cargo.toml (par exemple `c02_ex04_signe`), vérifier qu'il figure dans les membres du workspace racine, puis ajouter son README et mettre à jour le tableau.
