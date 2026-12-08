# Types de commit

Les messages de commit suivent [Conventional Commits](https://www.conventionalcommits.org/) :
`type(scope): description`, vérifiés par le hook `commit-msg` et par `./gitinette`
(non-respect à l'évaluation = 0).

La question à se poser : **qu'est-ce que ce commit change pour l'application ?**

## 1. Ce qui change le comportement de l'application

| Type | Quand l'utiliser | Exemple |
| --- | --- | --- |
| `feat` | une **nouvelle fonctionnalité** pour l'utilisateur | `feat(auth): add 42 OAuth login` |
| `fix` | la **correction d'un bug** : un comportement qui ne faisait pas ce qu'il devait | `fix(upload): reject files over size limit` |
| `perf` | le même comportement, **plus rapide ou moins coûteux** | `perf(search): cache BM25 index between queries` |
| `revert` | **annule** un commit précédent | `revert: feat(auth): add 42 OAuth login` |

## 2. Ce qui change le code sans changer le comportement

| Type | Quand l'utiliser | Exemple |
| --- | --- | --- |
| `refactor` | restructurer le code (renommer, découper, simplifier) **sans rien changer de visible** | `refactor(back): split routes into modules` |
| `style` | **mise en forme du code** uniquement : indentation, espaces, ordre des imports | `style(front): apply oxfmt` |
| `test` | ajouter ou corriger **des tests**, sans toucher au code testé | `test(workspace): cover role permissions` |

## 3. Ce qui entoure le code

| Type | Quand l'utiliser | Exemple |
| --- | --- | --- |
| `docs` | documentation : README, `AGENTS.md`, `docs/`, commentaires de doc | `docs: add commit types guide` |
| `build` | **construire ou lancer** le projet : Dockerfile, compose, Makefile, dépendances | `build(docker): add compose stack for front, back and postgres` |
| `ci` | la **CI** : `.github/workflows/` | `ci: add docker build job` |
| `chore` | le reste : entretien qui ne rentre dans aucune autre catégorie | `chore: initial project setup` |

## Confusions fréquentes

- **`style` n'a rien à voir avec le CSS.** Changer la couleur d'un bouton change ce que voit
  l'utilisateur : c'est un `feat` (nouveau design) ou un `fix` (affichage cassé). `style`, c'est
  quand **le code** change de forme et que **l'application reste strictement identique**.
- **`refactor` ou `fix` ?** Si un utilisateur peut voir la différence, ce n'est pas un `refactor`.
  Un « refactor qui corrige au passage un bug », ce sont deux commits.
- **`build`, `ci` ou `chore` ?** Prendre le type le plus précis : `.github/workflows/` → `ci` ;
  Docker, Makefile, dépendances (`Cargo.toml`, `package.json`) → `build`. `chore` en dernier recours.
- **Un commit qui hésite entre deux types** est souvent un commit à découper : une modification
  logique à la fois.

## Syntaxe

Format accepté par gitinette : `type(scope)!: description`, où `(scope)` et `!` sont facultatifs.

- **Scope** : *où* se situe le changement. Les parties du projet (`back`, `front`, `docker`) ou les
  domaines fonctionnels (`auth`, `upload`, `search`, `workspace`, `trash`).
- **`!`** : **changement cassant**, le code qui utilisait l'ancienne version doit être adapté.
  Exemple : `feat(api)!: rename /files to /documents` (le front doit suivre).

## Pourquoi c'est important

- **Le type dit qui est concerné** : `feat` / `fix` l'utilisateur, `refactor` / `style` / `test`
  les développeurs, `build` / `ci` l'outillage. Les outils Conventional Commits s'en servent pour
  générer un changelog et calculer la version (`fix` → patch, `feat` → mineure, `!` → majeure).
- **À l'évaluation, le type compte autant que le format.** gitinette ne vérifie que la syntaxe, mais
  `./gitinette --evaluation` affiche des commits tirés au hasard avec leur diff : l'évaluateur juge
  si le message correspond aux modifications. Un `style:` qui contient de la logique passe le hook,
  pas forcément l'évaluateur.
