# 021 — Shell v2 : journal des décisions

Rédigé le 2026-10-23 à partir des arbitrages rendus le même jour par l'utilisateur (débat
web D-1 à D-12, brief, direction) et de ses retours sur les maquettes du 2026-10-22. Les
décisions X1 à X31 traduisent ces arbitrages en choix de conception ; les choix peu
coûteux à défaire sont marqués « choix de Claude ». Restent : les **arbitrages demandés**
et les **questions** Q-021-1 à 14, toutes closes le 2026-10-23, ainsi que les décisions de la
planche des squelettes (X35 à X42) : la spec est validée.

Cadre : D7 (amendée), D8, D10, D11, D17, D31 (amendée), D34, D36 de
[`../001-cadrage/decisions.md`](../001-cadrage/decisions.md) ; 007/W1 à W18 ; 017/U2,
U14 ; 022 (validée, A1 à A8) ; 006/H19 ; 020 ; ADR 0025, 0037, 0038 ; spec 018 (non
fusionnée).

## Arbitrages rendus (2026-10-23, utilisateur)

- **D-1 framework : Vue 3** (« Franchement on va prendre vue »), après le prototype
  comparatif Vue 3 + Reka UI contre React 19 + React Aria (tâche 021-1, faite ;
  [`005-framework-web.md`](../../docs/spikes/005-framework-web.md)) ; D17 et l'ADR 0011
  inchangées.
- **D-2** framework et `@kartenn/ui` par l'import map (amende l'ADR 0025).
- **D-3** DOM léger pour les plugins de première partie.
- **D-5** `@tanstack/query-core` dans le SDK, adaptateur fin selon D-1, invalidation par
  SSE.
- **D-6** tranché par la 022 (SSE, un point d'accès).
- **D-7** optimisme au présent seulement ; 202 « proposé, en revue » ; 412 relit sans
  perdre la saisie.
- **D-10** budgets bloquants : INP ≤ 200 ms p75, navigation en cache ≤ 100 ms, CLS ≤ 0,05,
  arbre de 10⁵ ≤ 5 % de trames perdues, plafond de mémoire chiffré après le prototype.
- **Brief tour 2** : barre latérale repliable, palette Ctrl+K, fil d'Ariane ; barre d'état
  haute (pastille de date, bande hors présent, « Brouillon (n) » ouvrant un panneau).
- **Brief tour 3** : raccourcis complets et découvrables (Ctrl+K, `/`, `g` + lettre, `c`,
  `e`, `?`) ; états sobres et utiles.
- **Retours du 2026-10-22** : édition en place selon les droits (par le brouillon ou le
  changeset), filtres typés, clé et libellé, codes visibles, permissions `module.action`.

## Synthèse
- X1 cadre : barre latérale, barre d'état, surface en panneaux ; squelette statique.
- X2 espaces de la barre latérale, déclarés par les plugins.
- X3 palette Ctrl+K : navigation, actions, objets, commandes des plugins.
- X4 fil d'Ariane sur chaque écran.
- X5 pastille de date et bande ambre ; règles d'écriture de W9 gardées.
- X6 « Brouillon (n) » et panneau non modal.
- X7 jeu de raccourcis, un registre, affichage partout.
- X8 raccourcis sans conflit, désactivables (2.1.4).
- X9 à X14 écrans : référentiel, changesets, brouillon, administration, plugins, session.
- X15 édition en place vers le brouillon par défaut ; Ctrl+Entrée applique.
- X16 optimisme au présent ; rendu de 202, 412, 422, 403.
- X17 aucun déplacement dans un arbre à parent déduit ; la place d'un préfixe suit sa valeur, relue du serveur.
- X18 filtres typés tirés du contrat ; URL = paramètres de l'API.
- X19 libellés : API (018), puis catalogue, puis clé.
- X20 codes et `Request-Id` dans toute erreur.
- X21 cache partagé, clés datées, ETag opaque, `as_of` immuable.
- X22 préchargement à l'intention, attente bornée à 100 ms.
- X23 un flux SSE par navigateur, contrat de la 022, dépendants, comparaison sur `version`.
- X24 invalidation de ses propres écritures sans attendre le flux.
- X25 SDK 1.0 sans framework.
- X26 import map étendue, plages `ui` et `framework`, espace au manifeste.
- X27 DOM léger en première partie ; tiers au choix ; exemple sans framework.
- X28 i18n de la 007 gardée.
- X29 WCAG 2.2 AA étendu ; consultation à 320 px, édition ≥ 1024 px.
- X30 budgets étendus, bloquants, resserrés par le prototype D-1.
- X31 bascule en un bloc : nouveau shell complet dans `web/v2/`, un commit de bascule.
- X32 déplacement à parent déclaré : cibles vérifiées (cycle, type, droits, présent) avant mise en évidence.
- X33 aucun optimisme pour un déplacement ; le serveur reste seul juge.
- X34 invariant d'affichage des arbres, test de propriété de bout en bout.
- X35 espaces : Référentiel, Changesets, Réseau, Machines, Politique, Flux, Administration.
- X36 la matrice de politique écrit dans le brouillon du shell.
- X37 deux files d'instruction liées ; actions de plugin sur le type `changeset`.
- X38 point d'extension `widget` pour l'Accueil.
- X39 parent d'entité ou de site par menu ; glisser pour l'hébergement et l'ancrage seulement ; domaine immuable.
- X40 vue Interfaces ; onglets sur les types de module.
- X41 contrat du serveur complété avant les écrans.
- X42 libellés par dictionnaire `GET /v1/labels`, invalidé par l'événement `labels`.

## X2 — Espaces
- Décision : `referential`, `changes`, `network`, `hosts`, `policy`, `flows`, `admin`
  (dans cet ordre, Administration en dernier) ; un plugin déclare `space` ; un espace sans
  entrée visible est masqué.
- Pourquoi : planche des squelettes : référentiel d'abord, travail en cours, puis les
  modules du réseau vers la sécurité ; Politique et Flux séparés (deux publics : le
  responsable sécurité ; les demandeurs et instructeurs).
- Rejeté : un seul espace « Sécurité » (neuf entrées, deux publics).
- Décidé par : l'utilisateur (2026-10-23, Q-021-5)

## X5 — Contexte temporel
- Décision : forme du brief (pastille, bande ambre) ; règles de W9 gardées :
  `valid_at` seul → lecture datée, brouillon daté permis (`valid_from` prérempli),
  édition en place et modification rapide désactivées, la bande ne dit pas « écritures
  désactivées » ; `as_of` passé → lecture seule, toute écriture désactivée.
- Pourquoi : l'écriture au futur passe par la date d'effet d'un changeset (W9).
- Décidé par : l'utilisateur (2026-10-23, Q-021-13)

## X7, X8 — Raccourcis
- Décision : table du design ; un registre unique ; un seul écouteur ; touches ignorées
  dans les champs, les composants à saisie, avec Ctrl/Alt/Méta ; réglage qui coupe les
  raccourcis à une touche.
- Pourquoi : brief tour 3 ; WCAG 2.1.4 exige de pouvoir couper un raccourci à un
  caractère, ou de ne l'activer qu'au focus ; les lecteurs d'écran en mode navigation
  consomment les lettres avant la page, mais pas en mode formulaire : la portée « hors
  champ » évite le conflit.
- Décidé par : l'utilisateur (jeu) ; règles : choix de Claude

## X15 — Édition en place
- Décision : une édition de cellule ajoute une opération au brouillon (« Brouillon (n) »),
  appliqué en lot avec un seul motif ; Ctrl+Entrée applique cette seule édition tout de
  suite par la modification rapide, motif demandé alors.
- Pourquoi : REQ-007-25 exige un motif à chaque modification rapide : à la cellule, ce
  serait une friction ; le brouillon groupe plusieurs cellules en un changeset, avec un
  motif, une simulation et une revue éventuelle.
- Rejeté : application directe à chaque cellule ; brouillon seul (pas de chemin rapide).
- Décidé par : l'utilisateur (2026-10-23, Q-021-1) ; REQ-007-25 amendée

## X17 — Arbres à parent déduit
- Décision : aucun déplacement (glisser, couper-coller, « Déplacer vers… ») dans l'arbre
  des préfixes ni dans tout arbre déduit de l'inclusion ; la place d'un préfixe change par
  sa valeur, par le brouillon ; l'arbre est relu du serveur ou montré en aperçu depuis la
  simulation, jamais recalculé par le client.
- Pourquoi : retour de l'utilisateur du 2026-10-23 : un glisser dans cet arbre peut
  afficher des conteneurs qui contiennent des plages plus grandes que ce que le préfixe
  permet ; la place découle de la valeur (D34).
- Décidé par : l'utilisateur (2026-10-23)

## X32 — Déplacement à parent déclaré
- Décision : `canMove` vérifie cycle, compatibilité de types (contrat), droits sur les deux
  bouts, présent ; cible refusée avec motif et code, dépôt sans effet ; « Déplacer vers… »
  limité aux cibles valides.
- Pourquoi : retour du 2026-10-23 ; une cible mise en évidence doit être une cible
  possible.
- Décidé par : l'utilisateur (principe) ; ordre des contrôles : choix de Claude

## X33 — Pas d'optimisme structurel
- Décision : un déplacement n'est montré à sa nouvelle place qu'après confirmation
  (simulation ou réponse) ; attente à la place d'origine ; refus visible avec code ; tests
  où le client accepte et le serveur refuse.
- Pourquoi : retour du 2026-10-23 ; un déplacement change la structure lue par d'autres
  vues (occupation, héritage) : l'annuler après coup affiche, un temps, un arbre faux.
  D-7 (optimisme au présent) reste vrai pour les valeurs.
- Décidé par : l'utilisateur (2026-10-23)

## X34 — Invariant d'affichage
- Décision : aucun nœud sous un parent que les données ne soutiennent pas ; garde du
  composant (020/B32) et test de propriété de bout en bout.
- Décidé par : l'utilisateur (2026-10-23)

## X18 — Filtres
- Décision : les paramètres de l'URL sont ceux de l'API ; le modèle des filtres est tiré
  du contrat au build (comme `dated.ts`) et des déclarations de propriétés à l'exécution.
- Pourquoi : un lien partagé est une requête de l'API (REQ-007-22) ; pas de seconde
  grammaire à maintenir.
- Décidé par : choix de Claude

## X21, X23 — Cache et flux
- Décision : ADR 0037 ; un flux par navigateur élu par `navigator.locks` et rediffusé par
  `BroadcastChannel` ; comparaison sur `version` ; index des dépendants.
- Pourquoi : 022 (R13 : un flux par navigateur) ; 006/H19 rend l'ETag opaque et composite :
  le contrat client de la 022 comparait l'ETag à `changeset`, ce qui ne tient plus.
- Décidé par : l'utilisateur (D-5, D-6) ; élection, dépendants : choix de Claude

## X30 — Budgets
- Décision : table du design ; shell initial ≤ 300 Ko gzip **framework et `@kartenn/ui`
  compris** ; plugin ≤ 50 Ko gzip hors partagés ; arbre ≤ 2 % de trames perdues (au lieu
  des 5 % de D-10) ; Flèche bas p75 ≤ 100 ms ; tas ≤ 64 Mo.
- Pourquoi : D-10 ; le partage par l'import map déplace le framework des plugins vers le
  shell ; le prototype D-1 mesure 0,2 % de trames perdues, des flèches à ≈ 15 ms et 19 à
  25 Mo de tas par écran sans ralenti : les seuils de D-10 laissaient trop de marge.
- Décidé par : l'utilisateur (D-10 ; 2 % de trames perdues confirmé le 2026-10-23) ; 50 Ko
  et périmètre des 300 Ko : choix de Claude (Q-021-11)

## X31 — Bascule en un bloc
- Décision : le nouveau shell est écrit complètement avant de remplacer l'ancien ; il vit
  sur `main` dans `web/v2/` (espace pnpm distinct, étape d'intégration continue propre,
  non servi) ; l'ancien ne reçoit que des correctifs ; liste de parité et parcours portés
  avant la bascule ; un seul commit branche le nouveau et supprime l'ancien.
- Pourquoi : jamais d'interface mêlant deux styles ; le SDK 1.0 et l'import map étendue
  sont incompatibles avec l'ancien shell et ses plugins, qui ne peuvent donc pas
  coexister dans le même espace.
- Rejeté : bascule en place par zones (recommandation initiale de Claude) ; branche
  longue hors de `main` (divergence, conflits).
- Décidé par : l'utilisateur (2026-10-23, Q-021-4)

## X35 à X42 — Planche des squelettes (2026-10-23, utilisateur)
- **X35 Espaces** : voir X2.
- **X36 Matrice** : les changements de la matrice vont au brouillon du shell
  (`policy.matrix.set` avec `if_match`) ; l'effet simulé (sections `policy.*` et
  `flow.flows`) est montré en pied de matrice et dans le panneau du brouillon ; remplace
  l'« ensemble en préparation » propre au plugin (017/Q-017-1).
- **X37 Files** : « À instruire » (cœur) et « Instruction » (Flux) coexistent, liées par
  l'action « Instruire dans Flux » sur les lignes issues d'une demande ; une action de
  plugin peut viser le type `changeset` (aussi « Effet sur la politique »).
- **X38 Widget** : nouveau point d'extension pour l'Accueil, au plus un par plugin, en
  lecture seule, filtré par la permission de la vue liée.
- **X39 Parents** : entités et sites par « Changer de parent… » (cibles valides,
  `core.anchor.cycle`), sans glisser ; glisser pour l'hébergement des machines et
  l'ancrage des groupes de VLAN seulement ; pas de « Changer de domaine » (domaine
  immuable, `core.domain.immutable`).
- **X40 Machines** : vue Interfaces (recherche par MAC, adresse, VLAN) ; onglets apportés
  sur des types de module (Interfaces sur un VLAN, Flux sur machine et interface).
- **X41 Serveur** : contrat complété avant les écrans (REQ-021-35) : paramètres de filtre
  déclarés dans l'OpenAPI, curseurs des anomalies, lacunes et non-conformités, liste des
  rapports de politique, aperçu d'une règle d'inférence (010/S36).
- **X42 Libellés** (spec 018 validée) : objets à clés seules ; dictionnaire
  `GET /v1/labels` négocié par `Accept-Language`, en cache par langue et révision,
  invalidé par l'événement `labels` ; codes toujours visibles.
- Lettres `g` : `h d p r a e s c i b x` pour le shell, `v m t q f` déclarées par les
  plugins, refusées si prises.

## Arbitrages (tranchés le 2026-10-23 par l'utilisateur)

- **A1 — 017/U2** : la 017 s'aligne ; U2 et U14 remplacées.
- **A2 — ADR 0025 et 007/W7** : amendés par l'ADR 0038, acceptée.
- **A3 — Contrat client de la 022** : le client compare `changeset` à la `version` du corps
  et invalide aussi les vues qui montrent l'objet ; design de la 022 amendé.
- **A4 — REQ-007-25** : édition en place vers le brouillon, appliqué en lot avec un
  motif ; Ctrl+Entrée applique une édition avec son motif ; REQ-007-25 amendée.
- **A5 — REQ-007-32** : remplacée par REQ-021-30 (300 Ko modules partagés compris, 50 Ko
  par plugin, bloquants).
- **A6 — Permissions** : le renommage est fait par la spec 018 (validée), côté serveur,
  avant le nouveau shell ; le shell montre les noms servis avec leurs libellés.
- **A7 — D17 et ADR 0011** : inchangées (D-1 : Vue 3).
- **A8 — 007/W17** : précisée (le cache n'est pas un magasin d'état d'application).
- **A9 — Bande hors présent** : W9 gardée ; pas d'« écritures désactivées » sous
  `valid_at` seul.
- **A10 — Compilateur de vue-i18n (2026-10-31)** : gardé, comme dans la 007 (« vue-i18n
  et CSP ») : les catalogues des plugins se compilent à l'exécution ; la ligne « i18n » de
  la pile retenue du design est amendée. Le test du build interdit `eval` et
  `new Function`.

Tranchés le 2026-11-01 par l'utilisateur (manques de contrat relevés par les tâches 11,
12, 16, 17 et 24) ; chaque amendement est additif et marqué « *amendé par la 021* » dans
la spec qu'il touche :

- **A11 — `TreeNode` (006)** : chaque nœud servi par `GET /v1/domains/{id}/roots` et
  `GET /v1/prefixes/{id}/children` porte `version` (dernier changeset qui a modifié
  l'objet, la valeur de son ETag) et, pour un préfixe, `occupancy` (même forme que
  `…/occupancy`, au même instant). Débloque l'édition en place dans l'arbre (12a) et la
  colonne d'occupation de la Topographie (11b), sans relire chaque objet.
- **A12 — `placements` dans la simulation (006)** : `ChangesetSimulated` gagne
  `placements: [{object, kind, before, after}]` (parent avant et après le changeset, au
  présent, pour chaque objet dont le parent change, déduit ou déclaré). Le shell en tire
  l'aperçu du brouillon dans l'arbre (REQ-021-17, 24b). Retenu contre une lecture de
  l'arbre sous brouillon (plus lourde) et contre l'abandon de l'aperçu.
  *Précisé par la 24a* : `placements` suit le filtre de lecture de l'arbre ;
  `placements_truncated` est gardé ; le crochet `ModuleHandler::parents` est gardé,
  additif avec un défaut vide, avant le gel.
- **A13 — Référence locale dans une valeur (004, 006)** : une valeur de propriété de
  type référence (`RawValue`) peut être `{"local": n}`, la référence locale d'un objet créé
  plus tôt dans le même changeset (REQ-004-4), résolue à l'application comme celles des
  opérations. « Créer un VLAN pour ce réseau » (E12) tient alors en un changeset atomique,
  au brouillon ou appliqué (17a, 17b). Retenu contre deux changesets successifs (non
  atomique).
- **A14 — Fin de session et requêtes de fond (005, 006)** : `SessionState` gagne
  `absolute_expires_at` (fin par durée absolue, RFC 3339 ; `expires_at` reste la plus
  proche des deux) ; le shell annonce la fin absolue deux minutes avant. Une requête qui
  porte l'en-tête `Kartenn-Background: ?1` (booléen de champ structuré, RFC 9651 § 3.3.6)
  n'est pas une activité : `authn` la traite comme les réponses du flux (`NotActivity`),
  elle ne prolonge pas `seen` et ne réémet pas le cookie. Le client le pose sur ses
  relectures de fond (événements, revalidation au focus). L'en-tête ne peut que priver une
  requête de son effet d'activité, jamais prolonger une session : aucun gain pour un
  attaquant qui le pose ou le retire (16a, 16b).

Tranchés le 2026-11-01 par l'utilisateur, après les tâches 14, 16a et 17 :

- **A15 — Rafraîchissement pendant une requête de fond (005, 006 ; complète A14)** :
  quand une requête de fond (`Kartenn-Background: ?1`) ou l'ouverture du flux
  d'événements rafraîchit les groupes, le cookie est réémis avec la dernière activité lue
  (`seen` inchangé) : le jeton de rafraîchissement tourné (RFC 9700 § 4.14.2) est gardé,
  rien n'est prolongé (ni la fin par inactivité ni la fin absolue). Sans rafraîchissement,
  A14 tient : pas de cookie. Une requête ordinaire concurrente peut voir son cookie
  remplacé par un `seen` plus ancien : la session raccourcit, sens sûr (16c).
- **A16 — Icône de l'état « en revue »** : l'œil des maquettes validées (`StatusBadge`),
  pas `git-pull-request` ; « À instruire » de la barre latérale garde la sienne.
- **A17 — `PATCH /v1/drafts/{id}`** : la route s'aligne sur REQ-006-13 et prend
  `application/merge-patch+json` uniquement ; le client passe en `merge: true`. Pas de
  compatibilité avant la première version (14a).
- **A18 — Place des VLAN** : espace `network` (REQ-021-2, design) ; la maquette E12, qui
  les met sous Référentiel, est corrigée à sa prochaine retouche.

Tranchés le 2026-11-02, après les tâches 11b et 18b :

- **A19 — Plugin Machines en Vue** (utilisateur) : le plugin Machines passe à Vue 3 et
  `@kartenn/ui`, comme les plugins policy et flow de la 017 ; il y gagne `TreeGrid`
  (arbre de l'hébergement à parent déclaré, glisser et son alternative au clavier),
  `DataGrid`, `Select` et `CodeBadge`. Le plugin d'exemple reste sans framework (tâche
  19) : les deux voies d'écriture d'un plugin restent couvertes (18c).
- **A20 — Entrée sur un nœud de la Topographie** (utilisateur) : Entrée ouvre la fiche,
  comme dans les autres grilles ; le « + » se joint par Tab dans la ligne ou par `c`
  (12a).
- **A21 — Colonne « Nature »** (utilisateur) : gardée dans la Topographie en priorité 2,
  bien qu'absente de la maquette E1.
- **A22 — Hôte d'un autre site** (session principale, d'après la 009, M11) :
  `machines.host.site_mismatch` reste un avertissement qui ouvre une anomalie ; le
  client le montre et le déplacement va au brouillon. Les tâches 18b et 24 disaient
  « refusé par le serveur », contre M11 : elles sont amendées.

- **A23 — Plugin de première partie en Vue** (2026-11-02, d'après la 18c) : DOM léger,
  conformément à l'ADR 0038 (décision 4), pas de racine d'ombre, pas de feuille propre
  (mise en page par `Stack`/`Cluster` de `@kartenn/ui`) ; lectures par des composables
  sur les observateurs du SDK, pas par `VueQueryPlugin` (utilisateur ; ADR 0038 amendée) ;
  hôte mince et composables écrits d'abord dans le plugin Machines (18ca), puis déplacés
  dans `@kartenn/ui` par une tâche de la bibliothèque avant la 017-2 (session principale,
  choix réversible).

- **A24 — Échange du jeton entre instances** (utilisateur, 2026-11-02, d'après la 16d) :
  conformément à D9, l'échange d'un jeton de rafraîchissement est sérialisé entre
  instances par un verrou en base (`pg_advisory_xact_lock` sur une empreinte du jeton),
  et non par l'affinité au répartiteur (16f).
- **A25 — Fenêtre de grâce de 30 s** (utilisateur, 2026-11-02) : le résultat d'un échange
  est gardé chiffré 30 s (ou le délai maximal d'une requête), sous la clé émetteur ×
  sujet × empreinte du jeton présenté : seul le porteur de l'ancien jeton l'obtient,
  et seulement dans ce délai (16f).

- **A26 — Indice d'opération d'un placement** (utilisateur, 2026-11-02, d'après la revue
  de la 24b) : chaque `Placement` porte `operation`, l'indice de l'opération qui place
  l'objet (`null` pour un objet déplacé par effet, enfant d'un préfixe inséré par
  exemple). Le client rapproche une création de son opération exactement, et non par
  l'ordre des opérations, qui se trompe sur une création de module ou sous `within`
  (24c). Précisé par la 24c (session principale) : `operation` est l'indice de la
  première opération qui écrit l'objet ; `null` reste réservé aux objets qu'aucune
  opération n'écrit (un objet modifié par une opération et déplacé par une autre garde
  l'indice de la première).

- **A27 — Pièces manquantes de `@kartenn/ui`** (utilisateur, 2026-11-03) : une tâche de la
  020 (29) ajoute au `TreeGrid` les états « déplacé dans le brouillon » et « aperçu »
  (demandés par le design, relevés par la 24b), et à la bibliothèque un composant de
  titre et un composant de liste de propriétés pour les plugins Vue sans feuille propre
  (A23, relevé par les 18cb et 18cc).
- **A28 — Lectures servies du module Machines** (utilisateur, 2026-11-03) :
  `GET /v1/interfaces?network=<id>` rend les interfaces d'un réseau avec leurs adresses
  en une liste paginée (fin de la lecture par machine de l'onglet « Interfaces », 18cc),
  et `/v1/machines` gagne un filtre « sans hôte » (premier niveau de l'arbre de
  l'hébergement en une page, 18cd) ; ajouts au contrat du module (18e, 18f).
  Amendée le 2026-11-15 (utilisateur, constat de la 11p10-e, tâche 006-32e) : sous le
  filtre `address` aussi, chaque interface porte `addresses`, même champ et même forme
  (`MachineCardAddress[]`) : celles des adresses demandées qu'elle tient et que
  l'appelant lit, une adresse illisible omise. Avec `network` et `address` ensemble,
  `addresses` rend celles qui répondent aux deux (demandées et dans le réseau).
- **A29 — Plancher des événements** (utilisateur, 2026-11-03) : il garde l'horizon de
  tout le cluster PostgreSQL ; sur un cluster partagé, les pages d'événements et les
  points de reprise prennent du retard (la remise n'attend pas). Limite connue, écrite
  dans l'ADR 0018, à revoir si kartenn doit partager son cluster (022-20).

Tranchés le 2026-11-03, d'après la liste de parité (26) :

- **A30 — Liens de la 007** (utilisateur) : ni servis ni redirigés ; la promesse du design
  § « Routes » est retirée (pas de compatibilité avant le gel). Les lignes de la liste de
  parité passent en `[-]`.
- **A31 — « Clore » depuis la fiche** (utilisateur) : porté (11g).
- **A32 — Opération en JSON brut dans le brouillon** (utilisateur) : retirée ; l'API reste
  le moyen d'écrire une opération à la main.
- **A33 — Autres trous de la liste** (session principale, choix réversibles) : le compte
  des opérations du brouillon dans la vue du plugin d'exemple est retiré (démonstration
  du SDK, sans usage) ; l'ajout d'une interface et son mode 802.1Q prouvés par un
  parcours vont à la 18g ; les gardes du parcours `smoke` (violation axe, script en
  ligne) prouvées par un test vont à la 21.

Tranchés le 2026-11-03 par l'utilisateur, d'après le banc web étendu (22) :

- **A34 — Enfants d'un nœud de l'arbre** : le cache garde jusqu'à 100 pages (10⁴ lignes)
  pour les enfants d'un nœud (`roots`, `children`), au lieu de 10 ; au-delà, un avis
  renvoie vers la liste filtrée « dans ce préfixe ». REQ-021-30 tient telle quelle (10⁴
  lignes défilées) ; la mémoire reste sous 64 Mo, vérifiée par le banc (24e). Une
  pagination en fenêtre glissante (lignes évincées derrière, curseurs gardés) viendra si
  plus de 10⁴ enfants deviennent un cas réel.
- **A35 — Navigation en cache** : le budget de ≤ 100 ms porte sur le p75 de dix
  navigations, le pire imprimé, comme les autres mesures répétées (INP, Flèche bas).

Tranchés le 2026-11-03 par l'utilisateur, d'après les 11g, 11i et 11j :

- **A36 — `Gap` structuré (006)** : le schéma `Gap` sert `rule` (code de la règle,
  `prop.resolution.expected_mismatch`), `resolved`, `expected` (valeurs brutes), `source` et
  sa révision ; `message` reste un texte lisible, sans représentation interne (`{:?}`).
  L'écran compose sa phrase avec les libellés (clé → libellé) et montre le code (11l, 11m).
- **A37 — Filtre `object` des anomalies (006)** : `GET /v1/anomalies?object=<uuid>`, sous le
  même filtre de lecture ; l'onglet Anomalies d'une fiche le lit directement (11k).
- **A38 — Droits de « Clore… »** : les maquettes E2, E12 et E27 passent aux noms servis
  (`<sorte>.edit`, `<sorte>.approval.self`) à leur prochaine retouche ; le code ne change pas.

- **A39 — Détail d'une anomalie stocké** (session principale le 2026-11-03, confirmé par
  l'utilisateur le 2026-11-09) : pour servir A36,
  la table `anomaly` gagne `detail jsonb` (facultatif, additif), écrit avec la violation
  (`Violation.detail`), rejoué par l'idempotence ; pour une lacune, `{property, resolved,
  expected, source, revision}`. Retenu contre un recalcul à la lecture (valeurs d'aujourd'hui
  et non celles de l'ouverture, sources externes appelées à chaque page). Une anomalie
  ouverte avant la migration 0075 n'a ses valeurs qu'à sa réévaluation. Une anomalie
  est une par (règle, objet, propriété de son `detail`) depuis la 11n (index
  `anomaly_one_open`, migration 0076) : deux propriétés en écart sur un même objet
  ouvrent deux lacunes ; une lacune antérieure à 0075 y reçoit `{property}`, la clé que
  son message cite en tête.
- **A40 — Invalidation des arbres bornée aux domaines** (l'utilisateur, 2026-11-09,
  relevé par la 22a ; précise X24) : un changement d'un préfixe, d'une plage ou d'une
  adresse n'invalide plus que les lectures d'arbre (`roots`, `children`) des domaines que
  l'événement `changes` nomme (`domains`, contrat de la 022) ; un déplacement reste sûr,
  le nouveau parent étant dans un domaine nommé. Dans un domaine touché, l'arbre se relit
  encore en entier ; ne relire que l'ancien et le nouveau parent demanderait le parent
  calculé côté client (D34) ou servi par la 022, et n'est pas retenu. Une écriture propre
  dont la réponse ne nomme pas ses domaines garde l'invalidation de tous les arbres.
  Retenu contre le statu quo : un arbre ouvert de 10⁴ lignes relisait ses 100 pages à
  chaque changeset, même hors de son domaine (80 % de trames perdues au banc, 22a).

## Questions (closes le 2026-10-23)

- **Q-021-1** — Édition en place : brouillon par défaut, en lot avec un motif ;
  Ctrl+Entrée pour une édition.
- **Q-021-2** — Déplacements : glisser pour l'hébergement des machines et l'ancrage des
  groupes de VLAN ; « Changer de parent… » au menu pour entités et sites ; pas de
  « Changer de domaine » (X39).
- **Q-021-3** — Un flux SSE par navigateur (`navigator.locks` et `BroadcastChannel`).
- **Q-021-4** — Bascule en un bloc depuis `web/v2/`.
- **Q-021-5** — Espaces : X2.
- **Q-021-6** — Lettres `g` : table de la planche (X35 à X42).
- **Q-021-7** — Mémoire : 64 Mo (prototype D-1).
- **Q-021-8** — Préchargement au survol : 60 ms.
- **Q-021-9** — `staleTime` 30 s pour le présent ; lectures datées passées fraîches pour
  toujours.
- **Q-021-10** — Libellés : dictionnaire de la 018 (X42).
- **Q-021-11** — 300 Ko gzip pour le shell, modules partagés compris ; 50 Ko par plugin ;
  bloquants.
- **Q-021-12** — Lecture dès 320 px, édition dès 1024 px.
- **Q-021-13** — Brouillon daté permis sous `valid_at` seul (W9).
- **Q-021-14** — Aucune couche de compatibilité ; le nouveau SDK est versionné **1.0**
  (règle de l'utilisateur : avant le gel, on casse librement, une réécriture repart à
  1.0).

## Arbitrages du 2026-11-11 (utilisateur, en cours d'implémentation)

- **Q-021-15 — Cadre hors session** (021-16i) : hors session, le cadre ne rend ni la barre
  latérale, ni la pastille de date, ni le compteur du brouillon ; l'en-tête et le contenu
  restent. Options pesées : cadre réduit, cadre complet (état d'alors). Retenu : cadre
  réduit (la bande temporelle et le panneau droit partent avec, choix de Claude à la 16i).
- **Q-021-16 — Ctrl+Entrée dans un arbre de plugin** (REQ-021-32, 021-24f) : un dépôt dans
  l'arbre d'hébergement du plugin des machines peut devenir un changeset immédiat, écrit
  par le shell pour le compte du plugin. Options pesées : amender REQ-021-32 (le changeset
  immédiat réservé aux arbres du shell, W10 entier), ouvrir une sous-tâche qui fait passer
  l'écriture par le shell. Retenu : la sous-tâche 24f, qui commence par une spec (W10,
  REQ-021-32, contrat d'écriture du SDK des plugins) à faire valider avant tout code.
- **Q-021-17 — Modifier une opération du brouillon** (021-14l) : « Modifier » sur une ligne
  rouvre le panneau d'édition de l'objet prérempli de l'opération, qui la remplace à sa
  place sous `If-Match`, simulation relancée. Options pesées : panneau d'édition, retirer
  puis refaire (design amendé). Retenu : panneau d'édition. *Maquette E5 amendée, validée
  par l'utilisateur le 2026-11-11 (021-14l)* : chaque ligne d'opération du brouillon
  (`EcranBrouillon.vue`, montré par E5) porte le crayon « Modifier » avant « Retirer » ;
  refusé avec sa raison pour une opération qu'aucun panneau n'écrit (la propriété posée
  de la maquette).
- **Q-021-18 — Colonnes de propriétés d'une liste** (021-12i) : aucune colonne de
  propriété par défaut ; le sélecteur « Colonnes » propose les propriétés déclarées pour
  le type, et le choix se garde par vue et par utilisateur comme les autres réglages de
  vue. Options pesées : choix au sélecteur, une colonne d'office par déclaration, maquette
  d'abord. Retenu : choix au sélecteur.
- **Q-021-19 — Valeur héritée modifiée en place** (021-12o, spec 003) : modifier une valeur
  héritée dans l'onglet Propriétés pose une valeur propre de l'objet, qui surcharge
  l'héritée ; la cellule le dit avant l'envoi (« surcharge la valeur héritée de
  <source> »), et retirer la valeur propre rend l'héritage. Options pesées : valeur
  propre, cellule sans éditeur avec renvoi vers la source. Retenu : valeur propre.
- **Q-021-20 — Version d'une modification remplacée** (021-14l, complète Q-021-17) :
  constat de la revue de la 14l, la première version écrivait l'opération remplacée sur
  la version de l'objet lue à l'ouverture du panneau, si bien qu'une opération en conflit
  (l'objet changé depuis son écriture) perdait ce conflit sans que rien ne le dise.
  Options pesées : garder l'`expected` d'origine ; rebaser sur la version lue en le
  disant ; rebaser sans rien dire. Retenu : garder l'`expected` d'origine — l'opération
  reste en conflit tant qu'il n'est pas résolu ; le panneau dit « L'objet a changé depuis
  cette opération » et montre les champs qui ont bougé (lus dans l'historique de l'objet) ;
  écrire sur la version courante demande l'action explicite « Reprendre sur la version
  actuelle ».
- **Q-021-21 — Garde de version d'une propriété au brouillon** (021-12h, revue) : constat,
  `assign_property` n'a pas d'`expected` au contrat, alors que les champs l'ont et que le
  `PATCH` du serveur pose un `expect` devant ses propriétés (`resources.rs`) ; sans garde,
  le brouillon écrirait sur une version jamais lue. Options pesées : `expect` hors compteur,
  `expect` compté comme une opération, pas de garde. Retenu (utilisateur, 2026-11-11) :
  `expect` hors compteur — l'édition en place pose `{op: "expect", kind, id, expected}`
  avec la version lue avant son opération, une seule fois par objet dans un même
  brouillon ; `operation_count` des brouillons ne compte pas les gardes (serveur), la
  liste du brouillon ne les montre pas, dit leurs violations sur l'opération de leur
  objet, et retire une garde avec la dernière opération de son objet.
- **Q-021-22 — Échap et la croix d'un panneau dont un champ est modifié** (021-12p,
  revue ; utilisateur, 2026-11-12) : constat, la première version de la 12p rendait Échap
  au panneau depuis un champ texte (comme depuis un combobox fermé), si bien qu'une Échap
  dans le panneau d'édition ou le panneau du brouillon le fermait et perdait la saisie
  sans rien demander, comme la croix. Options pesées : demander si modifié
  (« Abandonner les modifications ? » avant de fermer un panneau dont un champ a été
  modifié) ; un champ modifié garde Échap ; fermer sans demander. Retenu : demander si
  modifié — Échap ou la croix sur un panneau modifié demandent d'abord « Abandonner les
  modifications ? » (Abandonner, Continuer), comme le dialogue du secret ; un panneau
  intact se ferme tout de suite ; un combobox fermé laisse toujours passer Échap. En
  attendant la confirmation (021-12q), un champ texte garde Échap.
  Complément (021-12qa, revue ; utilisateur, 2026-11-12) : la première version de la 12qa
  gardait trois états à `modified` (absent : un champ texte gardait Échap, pour un hôte
  pas encore branché). Retenu : pas de rétrocompatibilité, un contrat souple et le plus
  cohérent possible — `modified` est un booléen (faux par défaut) et Échap n'a qu'une
  règle dans un panneau : une popup ouverte ou une composition le gardent ; sinon Échap,
  comme la croix et « Retour », ferme un panneau intact tout de suite et demande sur un
  panneau modifié ; un champ texte ne le garde plus. Les fermetures de l'hôte (`]`,
  compteur du brouillon) passent par la même question (`close()` exposé), un changement
  de route qui perdrait la saisie aussi (`ask()` exposé, garde de l'hôte) ; `modified`
  repassé à faux retire la question. Bouton d'annulation : « Continuer la saisie ».
- **Q-021-23 — Source d'une valeur et lacunes d'un objet** (021-11p, maquette E2) : `Resolved`
  sert la source de chaque valeur, et `GET /v1/property-gaps` accepte `object=` (comme A37
  pour les anomalies), en ajout au contrat. Options pesées : ajout au contrat, lectures côté
  client, retrait de la maquette. Retenu (utilisateur, 2026-11-13) : ajout au contrat.
- **Q-021-24 — Motif et auteur de l'historique** (021-11p) : `Version` sert le motif et
  l'auteur de son changeset ; l'auteur est servi comme référence d'identité résolue à la
  lecture, jamais recopiée, pour que la pseudonymisation (REQ-004-33) l'efface partout.
  Retenu (utilisateur, 2026-11-13) : « ok pour motif et auteur mais anonymisation » — le
  nom se lit à un instant donné mais ne doit pas rester accessible au-delà d'une durée de
  conservation (RGPD). La pseudonymisation existe par personne (004, 005) ; son
  déclenchement automatique au terme d'une durée de conservation n'existe pas et demande
  une spec (question ouverte, à rédiger avec l'utilisateur, hors de la 021).
- **Q-021-25 — Tri des listes** (021-11p) : l'ordre de la clé seul, la maquette amendée ;
  pas de paramètre `sort`. Retenu (utilisateur, 2026-11-13). *Maquettes E1 à E3 amendées
  le 2026-11-13 (021-11p6), selon cet arbitrage* : aucune colonne triable (`sortable`
  ôté, plus de flèche ni d'`aria-sort`) sur la table du nœud d'E1, les propriétés et
  l'historique d'E2, la liste d'E3 ; leurs lignes dans l'ordre de la clé servi par l'API
  (propriétés d'E2 par clé, masquées comprises, comme `PropertiesTab` ; versions d'E2 de
  la plus récente à la plus ancienne) ; filtres de colonne gardés. Les vues du
  référentiel n'en montraient déjà aucun. Les autres écrans gardent leur tri jusqu'à leur
  propre tâche.
- **Q-021-26 — Comptes des onglets de la fiche** (021-11p, maquette E2) : retirés de la
  maquette ; aucune lecture de plus. Retenu (utilisateur, 2026-11-13). *Maquette E2
  amendée le 2026-11-13 (021-11p6), selon cet arbitrage* : aucun compte sur les onglets
  du cœur ni sur ceux des plugins (Machines) ; l'onglet Flux garde son état de
  chargement. `RecordView.vue` n'en montrait déjà aucun.
- **Q-021-27 — Déclarations filtrables** (021-11p) : `GET /v1/property-declarations`
  accepte `carrier=<sorte>` et `q=` (clé, libellé), en ajout au contrat ; le shell cesse de
  lire dix pages. Retenu (utilisateur, 2026-11-13).
- **Q-021-28 — Acceptation de REQ-021-18** (021-11p) : amendée en « préfixes d'un domaine
  filtrés par `core.site` et `core.owner` » (`core.site` porté par les préfixes seulement,
  non hérité). Retenu (utilisateur, 2026-11-13).
- **Q-021-29 — Qui lit le nom de l'auteur d'une version** (021-11p2) : le nom de l'auteur
  (`Version.author.name`) est servi à qui lit l'objet, sans `core.rbac.read` (les rôles
  livrés `reader` et `editor` ne la détiennent pas). Options pesées : nom sous
  `core.rbac.read` (référence sans nom sinon), nom à tout lecteur de l'objet. Retenu
  (utilisateur, 2026-11-13) : à tout lecteur de l'objet ; la pseudonymisation l'efface
  toujours, le nom étant relu dans les identités à chaque requête (« personne #… »).
- **Q-021-30 — Motif d'une version hors de `core.changeset.read`** (021-11p2) : le motif
  du changeset (`Version.motive`) est servi avec l'objet, à qui le lit, bien que les
  routes `/v1/changesets` le gardent sous `core.changeset.read`. Retenu (utilisateur,
  2026-11-13).

## Questions du 2026-11-14 (tâche 24f, arbitrées par l'utilisateur le 2026-12-11)

Spec de la 24f, proposée le 2026-11-14, validée le 2026-12-11 : amendement de REQ-021-32
(requirements), de W10 (design, tableau « Ce qui reste de la 007 ») et du contrat
d'écriture du SDK des plugins (design, § « Déplacement appliqué depuis un arbre de
plugin »). **Retenu par l'utilisateur le 2026-12-11** : Q-021-31 (a) `write.move` ; Q-021-32 (a)
dialogue du motif du shell ; Q-021-33 (a) garantie de parcours, les autres écritures du
SDK restant offertes ((b) et (c) écartées : la 24fe n'a pas d'objet) ; Q-021-34 (b)
clavier et « Déplacer vers… », un dépôt au pointeur toujours au brouillon ; Q-021-35 (a)
`1.0.0` inchangée. Le design suit ces choix. Point de départ : Q-021-16 (2026-11-11).

- **Q-021-31 — Forme de l'API offerte au plugin.** Ce que le plugin demande : un
  changement de parent appliqué tout de suite ; ce que le shell garde : le motif, le
  `?approval=self`, la garde de version, l'envoi.
  - (a) `write.move(op, node, target)`, entrée nouvelle à côté de `write.quick` ; issue
    propre `MoveNow` (appliqué, proposé, annulé, non offert, refusé). Coût : une entrée et
    un type de plus au contrat ; `draft.move` intact.
  - (b) `draft.move(op, node, { now: true })` : la même fonction, une option. Coût : le type
    rendu par `draft.move` s'élargit (appliqué, proposé, annulé) — chaque appelant revoit
    ses cas ; « draft » nommerait une écriture qui ne passe pas par le brouillon.
  - (c) Rien de neuf au SDK : le plugin demande le motif lui-même et appelle
    `changesets.submit(…, { approvalSelf: true })`, déjà offert ; seule W10 est amendée.
    Coût : nul en code, mais le shell ne contrôle ni le motif, ni l'opération, ni la garde
    de version ; chaque plugin réécrit le parcours de `useMoves`.
  - Recommandation : (a).
- **Q-021-32 — Qui demande le motif, et ce que montre le shell.**
  - (a) Un dialogue modal du shell (`Dialog` et `CommitForm`, calque `#k-layers`), ouvert
    par le SDK (`writeHost.onAsk`) : la phrase « <nœud> sous <cible> » écrite d'après les
    lectures du shell, motif prérempli, focus rendu à la ligne à la fermeture. Coût : un
    dialogue là où une cellule a une ligne du motif sous sa grille (le shell ne peut pas
    insérer de ligne dans le DOM du plugin) ; une lecture de plus par objet nommé, en
    cache le plus souvent.
  - (b) Une ligne du motif rendue par le plugin sous son arbre, composant de `@kartenn/ui`
    tiré de `QuickApply.vue`, le motif passé à `write.move`. Coût : même rendu que
    l'édition en place, mais le motif et la phrase sont ceux du plugin — le shell n'a plus
    de geste ni de parole propres ; un composant de plus à `@kartenn/ui`.
  - Recommandation : (a).
- **Q-021-33 — Surface de sécurité.** Un plugin est du code de confiance, avec la session
  (REQ-007-10, ADR 0025), et le SDK 1.0 lui offre déjà `write.quick`,
  `changesets.submit`, `drafts.submit` et le client `api` : rien, dans le document, ne
  l'empêche d'écrire sans geste.
  - (a) Garantie de parcours : `write.move` n'envoie rien sans activation transitoire de
    l'utilisateur, sans que l'opération soit exactement le changement de parent nommé,
    sans `canMove`, sans `<type>.approval.self`, ni sans le motif du dialogue du shell ;
    le design dit qu'elle protège de l'erreur d'un plugin honnête, pas d'un plugin
    hostile ; les autres écritures du SDK restent offertes (REQ-021-25). Coût : contrôles
    et tests dans le SDK ; aucune promesse de cloisonnement.
  - (b) (a), et les écritures retirées du contrat public (`write.quick`,
    `changesets.submit`, `drafts.submit`, méthodes d'écriture de `api` déplacées vers
    `@kartenn/sdk/host`) : `draft.add`, `draft.move` et `write.move` seuls chemins
    d'écriture offerts. Coût : REQ-021-25 amendée, contrat cassé (aucun plugin de `web/v2`
    ne les emploie aujourd'hui) ; toujours pas une frontière (`fetch` reste), une tâche
    de plus (24fe).
  - (c) Cloisonnement réel : plugins dans un cadre d'une autre origine, pont par
    `postMessage`. Coût : contredit l'ADR 0025, l'ADR 0038 (DOM léger, composants
    partagés) et D17 ; hors de la 24f.
  - Recommandation : (a) ; (b) si l'utilisateur veut que le contrat du SDK dise la règle
    de W10 au lieu d'une convention.
- **Q-021-34 — Le geste dans l'arbre** (`@kartenn/ui`, `MoveIntent.now`).
  - (a) Clavier (Ctrl+X puis Ctrl+Entrée sur la cible), « Déplacer vers… » (Ctrl+Entrée
    et l'action « Appliquer maintenant »), et un dépôt au pointeur avec Ctrl (⌘) tenu.
    Coût : Ctrl tenu pendant un glisser signifie « copier » pour la plateforme
    (`dropEffect`), invisible et sans équivalent au toucher.
  - (b) Clavier et « Déplacer vers… » seulement ; un dépôt au pointeur va toujours au
    brouillon. Coût : le pointeur seul passe par « Déplacer vers… » pour appliquer tout de
    suite.
  - (c) Aucun geste dans l'arbre : « Appliquer maintenant » seulement dans une action du
    nœud (menu ou barre). Coût : REQ-021-32 (« avec Ctrl+Entrée ») amendée ; geste
    différent de l'édition en place.
  - Recommandation : (b).
- **Q-021-35 — Version du SDK web 1.0** (et de `@kartenn/ui`).
  - (a) Rester en `1.0.0` : pas de compatibilité avant le gel (consigne du 2026-10-23),
    ajouts notés au CHANGELOG, plages `^1.0.0` des manifestes inchangées. Coût : un plugin
    qui emploie `write.move` ne peut pas l'exiger par sa plage tant que le gel n'est pas
    venu.
  - (b) `1.1.0` (ajout compatible) : le plugin des machines déclare `sdk: ^1.1.0` et
    `ui: ^1.1.0`, un shell plus ancien l'écarte `incompatible`. Coût : sens seulement le
    jour où shell et plugins se livrent séparément ; à refaire à chaque ajout.
  - (c) `2.0.0` : seulement si Q-021-33 (b) retire des écritures du contrat (rupture).
  - Recommandation : (a).

## Arbitrages du 2026-12-11 (utilisateur, en cours d'implémentation)

- **Q-021-36 — Édition dès 1024 px, plugins** (021-21g, REQ-021-29, complète Q-021-12) :
  constat de la 21c, la porte d'écriture du shell (`writesOf`, `useWrites`) ne lisait la
  largeur du cadre que pour les surfaces du shell ; un plugin ne recevait que la période
  (`context.time`), si bien que ses écritures et ses commandes de palette restaient
  offertes sous 1024 px. Options pesées : la largeur du cadre publiée dans le contexte du
  SDK à côté de la période, écritures et commandes des plugins par la porte du shell ; la
  porte du shell seule, sans largeur publiée (le plugin ne saurait ni dire pourquoi son
  écriture est refusée, ni la refuser dans sa vue) ; les plugins exemptés de REQ-021-29.
  Retenu (utilisateur, 2026-12-11) : la largeur publiée dans le contexte, et la porte du
  shell pour les écritures et les commandes de palette des plugins, motif `narrow`. Le
  contrat est écrit au design (« API des plugins », « Contexte et porte d'écriture ») :
  `context.width`, `writeGate`, `Command.writes`. Le SDK reste en 1.0.0 (Q-021-14 : aucune
  compatibilité avant le gel, Q-021-35). La 24f (Q-021-31 à 35, `write.move`) n'en dépend
  pas.
