# Consignes : Faire évoluer la calculatrice avec des fonctions

## Étape 1 — Extraire la saisie d'un nombre dans une fonction

Tu as du code dupliqué pour lire un nombre (deux fois la même boucle). Crée une fonction :

```rust
fn lire_nombre(message: &str) -> i32
```

- Elle prend un message en paramètre (ex: `"Please enter first digit:"`)
- Elle contient la boucle de saisie + parse
- Elle retourne le `i32` validé
- Appelle-la deux fois dans `main` pour remplacer le code dupliqué

## Étape 2 — Extraire le calcul dans une fonction

Crée une fonction :

```rust
fn calculer(a: i32, b: i32, operateur: &str) -> Option<i32>
```

- Elle prend les deux nombres et l'opérateur
- Elle retourne `Some(resultat)` si l'opérateur est valide, `None` sinon
- Dans `main`, utilise `match` sur le retour pour afficher le résultat ou un message d'erreur

> **Notion à découvrir** : le type `Option<T>` qui représente une valeur optionnelle (`Some(valeur)` ou `None`).

## Étape 3 — Gérer la division par zéro

Dans ta fonction `calculer` :

- Si l'opérateur est `"/"` et que `b == 0`, retourne `None`
- Adapte le `main` pour afficher un message d'erreur spécifique dans ce cas

## Étape 4 — Passer aux `f64`

Remplace `i32` par `f64` pour supporter les nombres décimaux :

- Modifie `lire_nombre` pour qu'elle retourne un `f64`
- Modifie `calculer` pour qu'elle prenne et retourne des `f64`
- Teste avec des valeurs comme `3.14`

## Étape 5 — Ajouter des opérations

Ajoute de nouveaux opérateurs dans `calculer` :

- `"%"` pour le modulo
- `"^"` pour la puissance (regarde la méthode `.powf()` sur `f64`)

## Bonus — Aller plus loin

- Ajoute une option `"q"` pour quitter la boucle proprement au lieu de faire Ctrl+C
- Crée une fonction `lire_operateur() -> String` pour saisir et valider l'opérateur
- Sépare le code en modules : un fichier `src/calcul.rs` pour les fonctions de calcul
