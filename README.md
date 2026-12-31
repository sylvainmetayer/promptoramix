# Promptoramix — IA du tournoi Linkx

[![CI](https://github.com/sylvainmetayer/promptoramix/actions/workflows/ci.yml/badge.svg)](https://github.com/sylvainmetayer/promptoramix/actions/workflows/ci.yml)
[![Qualité](https://github.com/sylvainmetayer/promptoramix/actions/workflows/quality.yml/badge.svg)](https://github.com/sylvainmetayer/promptoramix/actions/workflows/quality.yml)
[![Quality Gate](https://sonarcloud.io/api/project_badges/measure?project=sylvainmetayer_promptoramix&metric=alert_status)](https://sonarcloud.io/summary/new_code?id=sylvainmetayer_promptoramix)
[![Coverage](https://sonarcloud.io/api/project_badges/measure?project=sylvainmetayer_promptoramix&metric=coverage)](https://sonarcloud.io/summary/new_code?id=sylvainmetayer_promptoramix)
[![Maintainability](https://sonarcloud.io/api/project_badges/measure?project=sylvainmetayer_promptoramix&metric=sqale_rating)](https://sonarcloud.io/summary/new_code?id=sylvainmetayer_promptoramix)
[![Reliability](https://sonarcloud.io/api/project_badges/measure?project=sylvainmetayer_promptoramix&metric=reliability_rating)](https://sonarcloud.io/summary/new_code?id=sylvainmetayer_promptoramix)
[![Security](https://sonarcloud.io/api/project_badges/measure?project=sylvainmetayer_promptoramix&metric=security_rating)](https://sonarcloud.io/summary/new_code?id=sylvainmetayer_promptoramix)

[![Rust](https://img.shields.io/badge/Rust-2024-orange?logo=rust)](https://www.rust-lang.org/)
[![Image](https://img.shields.io/badge/ghcr.io-promptoramix-blue?logo=docker)](https://github.com/sylvainmetayer/promptoramix/pkgs/container/promptoramix)
[![Linkx](https://img.shields.io/badge/tournoi-Linkx-8a2be2)](https://marmelab.com/linkx/#/classement)

Le druide qui fait sortir la potion magique d'un simple prompt.

IA pour le [tournoi Linkx](https://marmelab.com/linkx/) de Marmelab, écrite en Rust from scratch :
règles et notation réimplémentées, recherche alpha-bêta à approfondissement itératif.
Protocole : [`docs/protocole-ia.md`](https://github.com/marmelab/linkx/blob/main/docs/protocole-ia.md).

## Structure

| Fichier | Rôle |
| --- | --- |
| `src/pieces.rs` | formes, orientations distinctes, écriture canonique |
| `src/game.rs` | plateau en bitboard `u128`, chute, support intégral, connexion 8-voisins, passes, blocage |
| `src/notation.rs` | lecture / écriture de la notation, rejeu d'une partie |
| `src/eval.rs` | distance de connexion pondérée par la gravité, plus grande zone |
| `src/search.rs` | négamax PVS, table de transposition, killers, historique, limite de temps |
| `src/bin/linkx-server.rs` | service HTTP (toute route `POST`), signature HMAC obligatoire (sauf `LINKX_INSECURE=1`) |
| `src/bin/linkx-cli.rs` | coup pour une notation (`--ms`, `--depth`) ; `--legal` pour le contrôle croisé |
| `duel/` | banc d'essai contre l'IA de la maison officielle (Node 24) |

## Commandes

```bash
cargo test --release                 # tests unitaires
cargo run --release --bin linkx-cli -- "4Lr35 3Ir15" --ms 2000
PORT=8080 LINKX_INSECURE=1 cargo run --release --bin linkx-server   # en local ; en production LINKX_SECRET=…
curl -s localhost:8080/ -d '{"protocol":1,"game":"x","color":"blue","record":"","deadline_ms":6000}'
```

Variables du serveur : `PORT` (8080), `LINKX_SECRET` (obligatoire : toute signature invalide reçoit
un 401 ; absente ou vide, le serveur refuse de démarrer), `LINKX_INSECURE` (`1` : démarrer sans
secret, aucune vérification, pour les essais en local),
`LINKX_MARGIN_MS` (1500 : marge réseau retirée de `deadline_ms`, 800 jusqu'à la vague 3 qui y a perdu
une partie hors délai), `LINKX_THREADS` (1 : fils de
recherche par requête ; la plateforme envoie au plus deux requêtes simultanées), `LINKX_CONFIG`
(réglages `clé=valeur,…` de l'évaluation, pour les essais), `LINKX_GAMES` (3 : parties dont la
recherche est gardée d'un appel à l'autre, 0 pour repartir de zéro à chaque coup), `LINKX_PONDER`
(1 : réflexion pendant le tour adverse, 0 pour la couper), `LINKX_JOURNAL` (absent : chemin d'un
fichier où chaque appel est ajouté, horodaté, en plus de la sortie d'erreur, après la réponse ; les
appels refusés en 400 ou 409 y figurent aussi, les 401 une fois par minute au plus).

## Banc de duel

```bash
git clone --depth 1 https://github.com/marmelab/linkx.git duel/linkx-official
cargo build --release
cd duel
node crosscheck.ts 400          # nos règles contre l'arbitre officiel, position par position
node duel.ts --games 34 --openings --ours-ms 4500 --house-ms 900
```

L'IA de la maison du tournoi cherche 900 ms par coup (`searchQueue.ts`) ; le banc la reproduit.
`clones.ts` mesure, sur l'export « Mes parties », la part des coups de chaque adversaire que la
maison aurait joués : un clone se battrait hors ligne. Vague 2 : de 14 à 80 %, aucun clone, et les
adversaires qui nous battent en blanc sont parmi les moins proches (23 à 36 %).

```bash
node clones.ts linkx-parties.json --shard 0/3   # trois éclats en parallèle
```

## Journal et livre d'ouverture

`src/book.rs` est généré : pour chaque position de `examples/book_positions.txt`, une recherche
longue fixe le coup, retrouvé en jeu par son empreinte Zobrist. Entre deux rondes du tournoi, les
parties réelles enrichissent le livre : le serveur consigne chaque appel (`LINKX_JOURNAL`, un volume
sur flip ; à défaut, `docker logs`), `journal` en tire les positions de nos trois premiers coups que
le livre ne couvre pas, et `make_book` les analyse.

Après chaque vague, `./apres-vague.sh` enchaîne toute la routine et s'arrête à la première erreur
(prérequis : l'export « Mes parties » dans `linkx-parties.json` ; `HOMELAB`, `~/Documents/homelab`
par défaut, pour ansible). `LIVRE=non ./apres-vague.sh` s'arrête avant le calcul du livre et dit
combien de temps il prendrait (4 min sur 8 cœurs par position, à lancer plutôt sur GitHub) :

1. récupère le journal de flip dans `/tmp/coups.log` (ansible `fetch`) ;
2. ne garde que les appels de la vague (`DEPUIS=2026-12-31`, par défaut le jeudi le plus récent),
   puis `journal -- 5` ajoute à `examples/book_positions.txt` les positions non couvertes, puis `sort -u` ;
3. `wave` y ajoute les corrections des parties perdues (ci-dessous), affichées au passage ;
   une ligne déjà au fichier n'est pas ajoutée deux fois, la routine se relance donc telle quelle
   après un échec de `make_book` ; une position nue doublée par sa correction est retirée ;
4. `make_book -- 240 8 … --keep` puis `cargo fmt` ;
5. `wave` à nouveau : s'arrête si une victoire est touchée par le livre, à examiner à la main ;
6. `cargo test --release`, qui vérifie que chaque entrée du livre est légale.

Le livre se lit aussi en miroir gauche-droite, seule symétrie du jeu : une entrée pour `4Tr21`
répond aussi à `4Tr27`. `--keep` reprend les entrées déjà calculées et ne cherche que les lignes
nouvelles ou modifiées.

**Après une vague.** La plupart des adversaires sont déterministes, comme nous : une partie perdue
se rejoue à l'identique la semaine suivante si personne ne change de coup. `wave` lit l'export de
« Mes parties » (JSON), range nos positions en arbre et sort, pour chaque ligne perdue, le premier
de nos coups par lequel ne passe aucune partie gagnée, au format `notation ! coups joués`. Une
ligne `!` écarte ces coups de la recherche de `make_book` : le livre y jouera autre chose, sans
toucher aucune victoire. `wave` signale aussi toute victoire dont un coup changerait à cause du
livre. Une position qui figure déjà dans `examples/book_positions.txt` se corrige en remplaçant sa
ligne (`make_book` refuse les doublons).

Ce premier point n'est qu'un point de départ : le comparer, avec `make_book --out`, à la même
position cherchée sans exclusion. Si le coup écarté y reste le meilleur, l'erreur est plus loin
dans la partie : `blunders` la situe, et la correction se place sur ce coup-là (vague 1 : contre
Dagobah, `3Ir14` valait +2 481 et c'est `25`, six coups plus tard, qui perdait). Si toutes les
réponses y perdent, l'erreur est plus tôt : la correction remonte d'un cran, quitte à toucher des
victoires que `wave` liste alors.

Remonter d'un cran se paie : `wave` compare, dans chaque position, le bilan de nos coups sur toutes
les vagues exportées et signale « livre moins bon » quand le coup du livre a fait moins bien qu'un
autre. Vague 2 : contre `4Tr21`, `4Lr37` (correction de la vague 1) fait 1-8 là où `4Lr38` faisait
2-5 ; on est revenu à `4Lr38` et la correction est redescendue au coup suivant. Quand la recherche
juge la position perdue quel que soit le coup, le bilan réel départage mieux que le score.

Vague 3 : après `4Tr21 4Lr38 4Lr18`, `3Ir15` a perdu 6 fois sur 6 contre des adversaires qui
rejouent leurs lignes (Zelda, CNOFRA, LinkxdIn) ; écarté, toutes les autres réponses perdent par force
à 13 plis. Remonter d'un cran ne paie pas : sans `4Lr38` ni `4Lr37`, le mieux contre `4Tr21` est
`4Lr35` à -1 980, contre -1 388. Le livre joue donc `4Ss3`, perdant contre un jeu parfait mais inédit,
plutôt qu'un coup qui perdra à coup sûr la même partie.

Vague 10 : deux réponses n'ont jamais gagné, `4Tr27 4Tr23` (0-37) et `4Tr21 4Lr38 4Lr18 4Lsr24`
(0-35). `replies` joue toutes nos réponses à une position jusqu'au bout, l'adversaire ouvrant par son
meilleur coup, puis le deuxième, etc. :

```bash
cargo run --release --example replies -- "4Tr21" --ms 1000 --lines 8 --threads 6 [--only "4Lr38 4Lr34"]
```

Le nombre de victoires trompe : contre `4Tr21`, `4Lr34` gagne 15 parties sur 16 et perd la seule où
l'adversaire joue son meilleur coup (`4Lsr33`), après quoi presque plus rien ne tient. Un livre refait
sur quatre ouvertures avec ces bilans faisait jeu égal contre la maison, mais 2-48 contre notre
moteur, là où l'ancien faisait 16-34. Une telle réponse ne sert donc que là où il n'y a rien à perdre :

- `4Tr27` : `4Lsr15` (miroir de `4Lr34`) ; `4Lr32`, `4Lsr11`, `4Lsr13`, `4Lsr14` et `4Tr23` y ont fait 0-53 ;
- `4Tr21 4Lr38 4Lr18` : `4Lsr14` ; `3Ir15`, `4Lr35`, `4Lsr15`, `4Ss3` et `4Lsr24` y ont fait 0-50 ;
- `4Lsr14 4Lr37 3Ir17` : `3Lr32` ; `2r18`, `3Lr18`, `4Tr18` et `3Ir17` y ont fait 0-9.

Une ligne `notation = coup` fixe une entrée sans recherche : `b = 4Lr34` rend instantané notre
premier coup en bleu, celui que la recherche jouait déjà.

Vague 10, suite (export du 23/12, 400 parties) : sur 18 positions signalées par `wave`, cinq
corrections. Deux fautes de la recherche en direct, que la recherche longue corrige (`4Tr24 4Lsr11 2r15 3Ir12 12 2r15 3Ir14 4Lsr34 3Lr34` : `4Ss6` perdait là où `3Lr28`
gagne en 14 plis ; `4Lr34 4Lsr18 3Ir14 2r14 4Ss5 3Ir19 2r19 3Lr21` : `4Lr12`, perdant par force, au lieu
de `3L1`, +5 154 sans gain forcé),
`3Ir17` à la place de `2r17` (`replies` : 8/8 contre 7/8), et un coup fixé, `4Tr24 4Lsr11 3Ir15 3Ir12 2r12 = 2r15` (Haskell
a gagné avec lui et perdu avec `3Ir15`). Les lignes `4Tr24 4Lsr11 4Lsr31 4Lr38 …`, perdues par
force à 15 plis, remontent d'un cran : `4Lr38` fait 3-13 sur les cinq vagues, et `replies` donne
4/8 à `4Lsr18` contre 1/8 ; le livre touche donc trois victoires contre « I don't know what I'm
doing », seul adversaire à répondre `4Tr34`. Laissées telles quelles, sans réponse meilleure
démontrée : `4Lsr14 4Lr37 2r17` et `… 3Ir15` (`replies` 1/8 et 4/8 pour tous les coups), `4Lsr15` et
`4Lsr16` (le coup joué reste le meilleur), `4Tr23 4Lr37 4Lr17`, `4Tr21 4Lr38 4Lsr14` (position perdue,
chaque coup essayé a déjà perdu contre Dagobah, un coup neuf serait un pari), `4Lr33 3Ir13 4Lsr15`
(`4Lsr11` fait 0-3 contre Luge, mais bat `4Lr31` en autoduel à 1 s : 6 gains, 6 nuls, 0 perte).

Prolonger le livre au-delà des parties vues (vague 10, fin) : les corrections des vagues précédentes renvoient
vers des positions qu'aucune partie n'a encore atteintes (`4Tr27 4Lsr15`, `4Tr21 4Lr38 4Lr18 4Lsr14`,
`4Tr24 4Lsr11 4Lsr31 4Lsr18`, …). Pour chacune, les quatre meilleures réponses adverses (recherche à 3 s,
en écartant à chaque fois le meilleur coup) donnent des positions que `make_book` analyse (240 s) ; sur 20, 12 reçoivent le coup que le moteur
joue déjà seul (inutile, écarté). `book_test` joue le reste en paires depuis la position, coup du livre contre moteur
seul, temps égal des deux côtés, adversaire copie du moteur sans livre dont les deux premières réponses sont
tirées parmi ses trois meilleurs coups :

```bash
cargo run --release --example book_test -- candidats.tsv --ms 3000 --pairs 200 --threads 6 --seed0 5000
```

Seuils fixés avant de jouer : 16 paires à 2 s par entrée, gardée si la différence moyenne est d'au moins +0,05 ; puis
200 paires fraîches à 3 s par entrée gardée, le gain étant prouvé si la borne basse de l'intervalle bootstrap à 95 % est
au-dessus de 0 (seuil par entrée, sans correction pour le choix de 3 entrées parmi 8 ; la troisième, borne à 0,01, est la plus fragile). Résultat : trois entrées, +0,14 (0,06 à 0,22), +0,23 (0,17 à 0,29) et +0,05 (0,01 à 0,10), soit +0,14
(0,10 à 0,18) sur 600 paires. Les parties d'une même position sont corrélées (moteurs déterministes), et
l'adversaire est notre propre moteur : le gain réel dépend de la probabilité d'atteindre ces positions.

Deuxième passe (26/12/2026) : `extend_book` fait la première étape pour les corrections du livre d'au moins deux coups (trois réponses
adverses, recherche de 240 s, coup gardé s'il diffère de celui du moteur). Mêmes seuils, plus une correction pour le nombre
d'entrées jouées en preuve (intervalle à 99,4 % pour 8). Sur 12 candidats, 8 passent le tri et 6 la preuve (200 paires à
3 s chacun) : +0,15 à +0,57, borne basse la plus faible +0,09. Mesuré sur les machines de GitHub. La
sixième (`4Lr36 3Ir16 3Ir17 4Lsr12 4Lr16 3Lr26 3Lr28`, `2r13`, +0,32) n'est pas entrée : `wave` montre une partie gagnée
avec `3Ir13` à cet endroit.

Troisième passe (27/12/2026) : toutes les positions déjà vues sans correction et les 8 entrées les plus récentes, quatre
réponses adverses, mêmes seuils et même correction (23 entrées en preuve, intervalle à 99,8 %). Sur 49 candidats, 47 joués, 23
passent le tri et 16 la preuve : +0,11 à +0,65, borne basse la plus faible +0,04. Trois ont moins de 200 paires (30, 60
et 150) : dans les autres lots, le moteur jouait déjà ce coup seul. Une n'est pas entrée (`4Lr36 3Ir16 3Ir17`, `4Lsr14`, +0,39) : `wave` montre une partie gagnée avec `4Lsr12`.

Quatrième passe (27/12/2026) : six réponses adverses, sans les 61 positions déjà essayées, mêmes seuils et même correction
(16 entrées en preuve, intervalle à 99,7 %). Sur 33 candidats, 32 joués, 16 passent le tri et 11 la preuve : +0,11 à
+0,42, borne basse la plus faible +0,05. Une a 40 paires au lieu de 200, le moteur jouant déjà ce coup seul dans les
autres lots ; trois autres n'ont pas été jouées pour cette raison et ne sont pas entrées.

Cinquième passe (27/12/2026) : graines à partir de 40000, sans les 94 positions déjà essayées. Sur dix candidats, huit joués, un seul
passe le tri, puis la preuve : +0,35 sur 200 paires, borne basse +0,29.

Sixième passe (27/12/2026) : seulement les 49 positions du livre que `wave` n'a jamais fait corriger, graines de preuve à
partir de 60000. Onze candidats passent le tri, sept la preuve : de +0,14 à +0,55 par paire (170 à 200 paires, bornes basses de
+0,07 à +0,45, corrigées pour onze essais). Aucune des sept n'est atteinte par une partie gagnée de l'export du 25/12. Toutes les
entrées du livre sont maintenant passées par la méthode : la relancer demande de nouvelles parties.

Vague du 31/12/2026 (68 victoires, 22 défaites, dont 20 en blanc ; export de 400 parties) : onze coups fixés. Treize des 22 défaites
viennent de `4Tr21` et de son miroir `4Tr27`, où les deux paris de la vague 10 ont fait 0-7 (`4Lsr14`) et 0-5 (`4Lsr15`) : les
adversaires trouvent la réfutation, toujours la même. `replies` (3 s, 16 lignes) désigne à leur place des coups jamais joués :

- `4Tr21 4Lr38 4Lr18` et `4Tr27` : `4Lr34` (14/16) ; `4Tr21 4Lr38 4Lsr14` : `2r15` (9/16, contre 4/16 pour `2r18`) ;
- `4Lsr14` : `4Lsr12` (12/16, contre 7/16 pour `4Lr37`, 0-9 en vrai) ; `4Tr23 4Lr37 4Lr17` : `4Ss5` (13/16, contre 5/16) ;
- `4Lr33 3Ir13 4Lsr15` : `4Lr31` (12/16) et `4Lsr15 3Ir16 3Ir15` : `4Lsr18` (8/16) gagnent seuls la meilleure ligne adverse ;
- `4Lr35` : `3Ir15`, prouvé par `book_test` (+0,16 par paire, 200 paires, borne basse +0,04) ;
- `4Lr34 4Lsr16`, `4Lr34 3Ir14 … 3L1 2r16` et `4Tr24 4Lsr11 … 3Ir15` : le coup de la recherche longue, sans gain mesuré, pour ne pas
  rejouer la partie perdue.

Sauf pour `4Lr35`, ce sont des paris : le bilan de `replies` est surtout fait contre de mauvaises réponses. Trois autres coups prouvés ne
sont pas entrés : `4Tr27`, `4Lr32` (+0,16) a déjà perdu en tournoi, et `4Lsr13 … 3Ir14`, `15`, comme `4Lsr18 … 3Ir17`, `2r17`, remplaceraient
des coups qui n'ont fait que gagner. `4Lsr16` reste tel quel : `4Lsr14` y perd 0,38 par paire.

```bash
cargo run --release --example extend_book -- 0 1 240 3 4 > candidats.tsv
```

Ces trois étapes (`wave`, `make_book --keep`, `wave` pour les victoires touchées) font partie de
`./apres-vague.sh`.

Hors tournoi, un sparring d'une autre famille que la maison joue le même rôle : `mcts_duel` (UCT,
simulations guidées par l'évaluation) gagne rarement, mais quand il gagne c'est souvent par une
réplique que la maison ne joue jamais. `blunders` rejoue une partie et marque « ! » les chutes de
score vues par une recherche longue ; les positions ainsi relevées dans nos trois premiers coups
rejoignent `examples/book_positions.txt`.

**Rejouer une partie.** `docs/rejeu.html` est une page statique (aucun serveur, rien dans l'image) :
ouvrir le fichier, coller une notation, ou charger l'export « Mes parties », le journal du serveur
(`LINKX_JOURNAL`) ou la sortie de `blunders ... --json` (score et coup de la recherche à chaque coup
du joueur, chutes en rouge). Flèches, `Début`/`Fin`, curseur ou clic sur un coup ; clair ou sombre. Ses règles
sont comparées au moteur Rust position par position : `cargo build --release --bin linkx-cli`, puis
`node docs/rejeu-verif.mjs [export.json …]`.

```bash
cargo run --release --example blunders -- "<notation>" blue 3000 --json > partie.json
cargo run --release --example mcts_duel -- --ms 300 --mcts-ms 1000 --threads 6 --rounds 3
cargo run --release --example blunders -- "<notation d'une partie perdue>" white 3000
```

## Intégration continue

- `ci.yml` : `cargo fmt`, `clippy -D warnings`, tests ; puis image `ghcr.io/sylvainmetayer/promptoramix`
  contrôlée (`/health` puis un coup) et, sur `main`, poussée avec les étiquettes `main` et `sha-…`,
  **seulement si** `src/`, `Cargo.*`, `rust-toolchain.toml`, `Dockerfile` ou `.dockerignore` ont changé : chaque image poussée
  est redéployée sur flip, et un redémarrage pendant une vague coûte des parties (vague 3).
- `quality.yml` : `cargo deny check` (failles RustSec, licences et sources des dépendances,
  réglages dans `deny.toml`), aussi chaque lundi pour les failles publiées entre deux commits ;
  couverture `cargo-llvm-cov` et rapport Clippy envoyés à SonarQube Cloud
  (secret `SONAR_TOKEN`, analyse automatique désactivée côté SonarCloud).
- Renovate tient les actions et les crates à jour.

## Déploiement

En ligne sur <https://promptoramix.sylvain.cloud>.

L'image embarque deux binaires, `linkx-server-v3` (x86-64-v3 : AVX2, BMI2, LZCNT ; 8 % de temps en moins sur
la recherche, mêmes nœuds et mêmes scores) et `linkx-server-v2`. `docker-entrypoint.sh` lance le premier si
`/proc/cpuinfo` annonce toutes ses instructions, le second sinon : un hôte qui changerait de processeur ne
fait pas planter le service. La CI tourne sur un processeur récent : elle ne passe jamais par le repli.

Aucun redéploiement du mercredi soir au jeudi midi (vague de 0 h à 12 h, heure de Paris) : un
conteneur qui redémarre perd l'appel en cours, et le proxy peut répondre à sa place.

**Après une faute technique**, le journal tranche : une ligne pour la partie et le `record` fautifs
avec sa durée en ms veut dire que le coup est parti à temps (le retard est ailleurs : proxy, réseau) ;
aucune ligne, que l'appel n'a jamais atteint le service (redémarrage, proxy).

```bash
grep -F '[<id de la partie>]' /tmp/coups.log
```
