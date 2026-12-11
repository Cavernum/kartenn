---
status: approved
updated: 2026-10-27
---

# 021 — Shell v2 : conception

## Vue d'ensemble

Le shell v2 est la même application servie par kartenn-server (007/W2), réécrite sur
`@kartenn/ui` (020) et sur le SDK 1.0. Trois couches :

```mermaid
flowchart TB
  subgraph Navigateur
    UI["@kartenn/ui (020) : composants, jetons, feuille"]
    SH["Shell v2 : cadre, routes, écrans, raccourcis, palette"]
    PL["Plugins : DOM léger (1re partie) ou racine d'ombre (tiers)"]
    SDK["@kartenn/sdk 1.0 : client HTTP, QueryClient, clés, flux SSE, brouillon, contexte"]
    SH --> UI
    PL --> UI
    SH --> SDK
    PL --> SDK
  end
  SDK -- "REST /v1 (If-None-Match, If-Match)" --> S[kartenn-server]
  SDK -- "GET /v1/events (un flux par navigateur)" --> S
  S -- "shell, plugins, import map, CSP (007)" --> Navigateur
```

L'import map désigne `@kartenn/sdk`, `vue` (D-1 : Vue 3, build *runtime* de production sans
compilateur), `@kartenn/ui` et sa feuille ;
le shell et les plugins de première partie les marquent `external` (ADR 0038). Le
`QueryClient` vit dans le SDK, l'adaptateur au framework dans `@kartenn/ui` (ADR 0037).

## Ce qui reste de la 007

La 007 reste la spec du **serveur** et du **contrat des plugins** ; ses exigences client
sont gardées, amendées ou remplacées ainsi.

| 007 | Sort | Par |
|---|---|---|
| REQ-007-1 à 8 (service, en-têtes, configuration, répertoire, manifeste, SRI, capacités, à chaud) | gardées | — ; l'import map gagne trois entrées (REQ-021-26) |
| REQ-007-9 (chargement) | gardée, amendée | plages `ui` et `framework` (REQ-021-26) |
| REQ-007-10 (code de confiance) | gardée | — |
| REQ-007-11 (première partie) | gardée, amendée | DOM léger et `@kartenn/ui` (REQ-021-27) |
| REQ-007-12 (SDK) | amendée | version 1.0 (REQ-021-25) ; « sans framework » gardé |
| REQ-007-13 (points d'extension) | gardée, étendue | espaces, commandes, raccourcis (REQ-021-2, 3, 7) |
| REQ-007-14, 15, 16, 24 (contexte, client, bac à sable, contexte des plugins) | gardées | le client devient la fonction de requête du cache |
| REQ-007-17, 18, 19 (écrans) | remplacées | REQ-021-9, 10, 12 |
| REQ-007-20, 21, 22 (droits, exemple, URL) | gardées | — |
| REQ-007-23 (bandeau) | remplacée | REQ-021-5 (même règle, barre d'état et bande) |
| REQ-007-25 (modification rapide) | amendée | REQ-021-15, 16 (édition en place, optimisme, 202) |
| REQ-007-26, 27, 28, 29 (brouillon, identité, session, i18n) | gardées | présentation : REQ-021-6, 11, 14, 28 |
| REQ-007-30 (jetons) | remplacée | 020 (REQ-020-4 à 11) ; traversée du Shadow DOM gardée |
| REQ-007-31 (listes et arbre) | remplacée | REQ-020-19 |
| REQ-007-32 (budgets) | remplacée | REQ-021-30 |
| REQ-007-33 (WCAG) | gardée, étendue | REQ-021-29 |
| REQ-007-34 à 41 (E2E, émetteur, origine, navigateurs, licences, ajouts à l'API) | gardées | captures de la 020 en plus |
| W1 à W6, W8, W9, W14 à W16, W18 | gardées | — |
| W7 (SDK seule instance partagée) | amendée | ADR 0038 |
| W10 (écriture) | amendée | édition en place (X15) ; *validé le 2026-12-11* : déplacement d'un arbre de plugin appliqué par le shell pour son compte (tâche 24f, § « Déplacement appliqué depuis un arbre de plugin ») |
| W11 (vue-i18n) | gardée | D-1 : Vue 3 |
| W12 (Reka UI, jetons) | remplacée | 020, ADR 0036 |
| W13 (budgets) | remplacée | X30 |
| W17 (état dans l'URL, sans magasin global) | gardée, précisée | le cache du SDK n'est pas un magasin d'application : l'état de vue reste dans l'URL |

## Cadre (REQ-021-1 à 6)

Révisé par la 024 (M8, M15 ; disposition B arbitrée sur prototype, hors dépôt, le
2026-10-24).

```
┌──────────┬──────────────────────────────────────────────────────────────┐
│ marque   │ fil d'Ariane            pastille de date  Brouillon (n)  ☺ │  barre d'état (40 px)
│ Ctrl+K   ├──────────────────────────────────────────────────────────────┤
│ Espace A │ bande ambre « Lecture au … — Revenir au présent »  (hors présent)
│  entrée  ├──────────────────────────────────┬───────────────────────────┤
│  entrée  │ surface (une vue : tableau de    │ Détail │ Brouillon 3      │  panneau droit
│ Espace B │ bord, table, fiche, arbre)       │ opérations, simulation   │  420 px, en
│  …       │                                  │ ───────────────────────  │  surimpression
│          │                                  │ résumé ___________       │  non modale
│          │                                  │ description ______       │
│ replier  │                                  │ [Appliquer      |▾]      │
└──────────┴──────────────────────────────────┴───────────────────────────┘
```

- Barre latérale : 208 px, repliée 48 px ; fond `--k-sidebar-bg` ; espaces en
  `Disclosure` ; état replié en `localStorage` (`kartenn.sidebar`).
- **Espaces**, dans cet ordre (liste fermée, extensible par amendement) :
  `referential` (Référentiel : accueil, domaines, préfixes, plages, adresses, entités,
  sites, anomalies, propriétés), `changes` (Changesets : changesets, à instruire,
  brouillon, imports), `network` (Réseau : VLAN, groupes), `hosts` (Machines : machines,
  hébergement, interfaces), `policy` (Politique : matrice, règles et motifs, catalogue,
  inférence, conformité, rapports), `flows` (Flux : flux, instruction, non-conformités),
  `admin` (Administration, en dernier). Un espace sans entrée visible est masqué.
  Libellés dans les catalogues du shell.
- **Badges** : « À instruire » (`/v1/proposals`), « Instruction » (demandes de flux en
  attente), « Brouillon » (opérations du brouillon actif), « Anomalies » et « Inférence »
  (`/v1/anomalies` par règle) ; relus par le flux d'événements, jamais par sondage.
- Barre d'état : `Breadcrumb`, `DatePill`, `DraftCounter`, menu de l'utilisateur
  (langue, thème, densité, raccourcis à une touche, à propos, déconnexion).
- Bande : `TimeBand` sous la barre d'état, dans le repère `banner`, pleine largeur,
  `--k-band-bg` ; la barre et la bande sont des emplacements fixes du cadre, au-dessus de
  la surface qui défile dans le sien : elles ne couvrent jamais le focus (2.4.11).
- **Panneau droit** (`SidePanel`, 020) : région `complementary` non modale, 420 px par
  défaut, redimensionnable (poignée au clavier). **Tout s'adapte** (020, décision du
  2026-10-26, qui remplace la surimpression) : en classes large et standard, le panneau
  est à côté de la surface, qui se réduit à la largeur qu'il laisse, chacun défilant dans
  le sien ; en classe étroite il couvre la surface (`cover`), en classe compacte il est une
  feuille. La surface est un contexte d'empilement isolé (`isolation: isolate`) : ses
  en-têtes collants ne passent jamais au-dessus d'une couche. Onglets « Détail » (la sélection courante) et « Brouillon n » ; ouvrir le
  brouillon le met devant. Replié, il ne laisse qu'une languette au bord de fin de la
  surface (option `rail`, dans le flux : elle ne couvre rien, `cover` compris), dont le
  chevron « Ouvrir le panneau » le rouvre sur son dernier onglet ; son état (ouvert,
  onglet, largeur) est gardé en `localStorage` (`kartenn.panel`). Quand il couvre la
  surface (`cover`), jamais au-dessus d'une cellule en édition : la grille fait défiler la
  cellule active hors de la zone couverte.
- **Compteur du brouillon** (`DraftCounter`) : toujours visible, bascule du panneau
  (`aria-expanded`, `aria-controls`) : fermé, il l'ouvre sur l'onglet Brouillon ; ouvert,
  quel que soit l'onglet, il le ferme, et son icône de brouillon devient une croix
  (revue du 2026-10-25). Son menu (chevron) liste les brouillons de l'utilisateur (REQ-021-11).
- **Pied de l'onglet Brouillon** : résultat de la simulation (pastille d'état puis phrase,
  qui va à la ligne quand le panneau est étroit, jamais coupée : revue du 2026-10-25) ;
  `CommitForm`
  (résumé sur une ligne, description facultative) ; `SplitButton`. Action par défaut :
  « Appliquer » (`POST /v1/drafts/{id}/submission?approval=self`) si `/v1/me` donne
  `approval.self` sur tous les objets du brouillon et que la simulation ne signale aucune
  politique qui retient ; « Soumettre en revue » sinon. Le chevron offre aussi
  « Enregistrer le brouillon » (le motif est gardé dans le brouillon). Une entrée
  impossible reste dans le menu, désactivée, avec son motif en infobulle (permission
  manquante, politique). « Appliquer » préremplit le résumé (« Maintenance du
  référentiel », libellé du catalogue du shell) ; Ctrl+Entrée dans le formulaire lance
  l'action choisie. Un 202 de `?approval=self` (droit retiré entre-temps, politique) laisse
  le changeset en revue et montre le motif de la réponse.
- **Emplacements fixes** (024/M15) : barre latérale, barre d'état, surface et panneau sont
  posés par la grille du cadre ; chaque emplacement défile en interne
  (`min-inline-size: 0`, `overflow: auto`) ; aucune page ne défile horizontalement de 1024
  à 1920 px ; à 768 px, la barre latérale passe repliée et le panneau couvre la surface.
- `index.html` : squelette statique (barre latérale, barre d'état, deux panneaux vides en
  squelette) stylé par une feuille critique en fichier ; l'application monte dans la même
  géométrie.

## Routes

Les routes de la 007 ne sont plus garanties : pas de compatibilité avant le gel, les liens de l'ancien shell (`/?domain=`, `/properties`, `/search?q=`, `/:collection/new`, `/admin/service-accounts`…) ne sont ni servis ni redirigés (*amendé le 2026-11-03*, A30) ; les routes du nouveau shell :

| Route | Écran | Remarque |
|---|---|---|
| `/` | Accueil : tableau de bord de tuiles (`GET /v1/stats`, `widget` des plugins) | 024, maquette de l'accueil |
| `/topology`, `/topology?node=<id>` | Topographie : arbre du domaine et contenu du nœud choisi | maquette E1 |
| `/:collection` | liste avec filtres typés | E3 |
| `/:collection/:id` | fiche | E2 |
| `/changesets`, `/changesets/:id`, `/proposals` | changesets, différentiel, à instruire | E4 |
| `/drafts`, `/drafts/:id` | brouillons de l'utilisateur ; un brouillon en page | E5 ; le brouillon actif aussi en panneau partout |
| `/admin/*` | administration | E7 |
| `/x/<plugin>/<id>/*` | vue de plugin | E10 |
| `/help/shortcuts` | aide des raccourcis (aussi `?`) | E8 |
| `/_ui/*` | catalogue (hors production, 020) | — |

Chaque route déclare `meta.queries(params, time, query)` (requêtes à précharger : `time`
est le contexte daté de la cible, `query` sa requête, filtres d'une liste compris),
`meta.breadcrumb(params, t)` (libellés dans la langue de `t` ; le cadre ôte le lien du
dernier élément) et, pour une vue de plugin, `meta.modules(params)` (`base` et
`integrity` du plugin, dont les `modulepreload` partent avec les lectures). Contexte daté
de la cible : ses dates si elle en nomme ; sinon, au survol d'un lien, celles de la page
(que la navigation reportera) ; dans la garde, qui suit celle du temps, le présent (retour
explicite au présent).

## Raccourcis (REQ-021-7, 8)

| Touche | Action | Portée |
|---|---|---|
| Ctrl+K / ⌘K | palette | partout, même dans un champ |
| `/` | focus du filtre ou de la recherche de la vue | hors champ |
| `?` | aide des raccourcis | hors champ |
| `g` `d` / `p` / `r` / `a` / `e` / `s` | domaines, préfixes, plages, adresses, entités, sites | hors champ |
| `g` `c` / `i` / `b` | changesets, à instruire, brouillons (`/drafts`) | hors champ |
| `g` `x` | administration | hors champ |
| `g` `h` | accueil (tableau de bord) | hors champ |
| `g` `o` | Topographie | hors champ |
| `g` `v` | VLAN (écrans du cœur depuis la 026) | hors champ |
| `g` `m` / `t` / `q` / `f` | machines, matrice, conformité, flux (lettres déclarées aux manifestes des plugins, refusées si prises) | hors champ |
| `c` | créer dans la collection courante | hors champ, droit d'écriture, présent |
| `e` | modifier l'objet courant ou la cellule active | idem |
| Ctrl+Entrée | appliquer maintenant (édition en place) ; action choisie du bouton scindé | dans l'éditeur ; dans le pied du brouillon |
| Échap | fermer la couche, annuler l'édition | partout |
| `[` | replier ou déplier la barre latérale | hors champ |
| `]` | ouvrir ou fermer le panneau droit | hors champ |

- Un seul écouteur `keydown` sur `document` (phase de bouillonnement) : ignore
  `event.defaultPrevented`, `event.isComposing`, une cible éditable (`input`, `textarea`,
  `select`, `[contenteditable]`, rôle `textbox`, `combobox`, `searchbox`), une cible dans
  un composant qui déclare consommer les caractères (`data-k-typeahead`) ou un widget à
  recherche à la saisie (rôles `menu`, `menubar`, `listbox`, `tree`), une cible dans un
  dialogue, et toute combinaison avec Ctrl, Alt (AltGr compris) ou Méta (sauf Ctrl+K et
  Ctrl+Entrée). Une lettre tapée avec Verr. Maj compte comme sans. Séquence `g` : 1,5 s,
  close par toute autre touche nommée (Tab, Échap, une flèche).
- Registre des raccourcis dans le shell (`shell/src/shortcuts/registry.ts`) avec portée
  (`global`, `view`) : il refuse les mêmes touches deux fois et une touche seule qui ouvre
  une séquence ; les raccourcis de la vue d'un plugin passent par le SDK
  (`shortcuts.register`), qui refuse les touches du shell (`reserveKeys`) ; l'aide `?`, la
  palette et les menus lisent ce registre (une seule source). Une vue du shell donne `/`,
  `c`, `e` par `useViewAction` ; `c` ou `e` refusé dit sa raison par le statut poli de la
  vue (`say`) : hors du présent d'abord (`edit.why.past`), puis la raison de la vue (`why` :
  la permission manquante, aucun domaine) ; rien à modifier (aucune ligne, aucun nœud
  choisi), la touche se tait et passe (tâche 12k).
- Réglage « Raccourcis à une touche » (menu de l'utilisateur, `localStorage`) :
  désactivés, seuls Ctrl+K, Ctrl+Entrée et Échap restent (WCAG 2.1.4) ; l'aide le dit en
  tête et marque « (désactivé) » chaque touche seule que l'écouteur joue.
- Lettres choisies sur les mots français et anglais quand ils coïncident ; sinon sur
  l'anglais, la langue des identifiants (Q-021-6).

## Écrans (REQ-021-9 à 14)

Les écrans assemblent des composants de `@kartenn/ui` et n'écrivent pas de CSS hors des
primitives de mise en page. Chaque zone de données est une frontière d'erreur (une erreur
ne vide pas l'écran) avec ses trois états.

- **Accueil** : tableau de bord de tuiles sur `Grid` ; tuiles du cœur (objets par sorte,
  changements récents sur 7 et 30 jours avec l'histogramme par jour (`BarChart`), à appliquer, les
  miens en attente, anomalies ouvertes) puis `widget` des plugins ; une tuile a ses trois
  états ; les compteurs viennent de `GET /v1/stats` (`computed_at` en pied : « il y a
  2 min »), relus sur l'événement `stats`.
- **Topographie** : `TreeGrid` des préfixes (colonnes : préfixe, occupation, colonnes de
  plugins), enfants paginés, « + » sur un nœud qui ouvre le panneau d'édition de la sorte
  avec le nœud pour parent ; contenu du nœud choisi à côté.
- **Référentiel** : `DataGrid` des collections ; fiche en panneaux (attributs
  éditables en place, propriétés résolues avec `Popover` d'explication, occupation et
  prochain libre, historique en liste de versions, anomalies) ; onglets de plugins.
- **Changesets** : `DataGrid` filtrée ; fiche : `DiffList`, anomalies, actions de revue
  selon les droits (`MenuButton`), état par `StatusBadge` ; « À instruire » avec compteur
  dans la barre latérale.
- **Brouillons** : onglet du panneau droit et page `/drafts/:id` ; liste des opérations
  (retirer, modifier : le panneau d'édition de la sorte prérempli de l'opération, qui la
  remplace à sa place, Q-021-17 ; une modification garde la version sur laquelle elle a
  été écrite, l'objet changé depuis dit avec ses champs, « Reprendre sur la version
  actuelle » pour la réécrire, Q-021-20), simulation débrayée (400 ms, 024 § A ; `POST /v1/drafts/{id}/simulation`),
  violations par opération avec `CodeBadge`, motif, dates d'effet, soumission (clé
  d'idempotence). Page `/drafts` : `DataGrid` des brouillons (titre, opérations, dernière
  modification, suppression annoncée `expires_at`), reprendre, nouveau, supprimer.
- **Panneau d'édition par sorte** (REQ-021-36) : `EditPanel` dans l'onglet Détail, champs
  tirés du schéma de création ou de `PATCH` de la sorte (contrat), mêmes champs d'où qu'on
  vienne (arbre, table, palette, menu) ; ajoute au brouillon, ou applique par le bouton
  scindé. Une référence (domaine, parent, groupe, ancre) se choisit par un `Combobox` dont
  les suggestions viennent de `q` de sa collection (12j), non d'une première page lue ; un
  texte saisi sans suggestion prise est refusé, rien n'est deviné.
- **Administration** (droits par groupes, spec 025) : écrans de la 007 sur `DataGrid`,
  `Dialog`, `FormField`. Entrées de l'espace : **Groupes**, **Rôles**, **Identités**,
  **Comptes de service**, **Émetteurs**, **Audit** ; plus d'entrée « Liaisons » : une
  liaison (un rôle sur un périmètre) s'ajoute, se modifie et se retire depuis son groupe
  (025, G4). Listes du panneau droit en colonnes alignées (024-11) : l'entrée à gauche
  (libellé puis clé, qui passe à la ligne avant la clé, jamais dans la clé), la valeur à
  droite (sorte, périmètre, nom servi, avec la fin d'une appartenance ou d'une liaison
  temporaire en seconde ligne), puis une colonne d'actions à place fixe (`IconButton`).
  - Le groupe choisi s'ouvre dans l'onglet Détail : ses membres (identités et groupes de
    l'IdP `émetteur / groupe`, la sorte affichée : personne, compte de service, compte de
    secours, groupe de l'IdP ; action Retirer), puis ses « Rôles sur périmètres » (libellé
    et clé du rôle, périmètre ; actions Modifier, Retirer) ; « Ajouter un membre » et
    « Ajouter un rôle » sous leur liste ; Modifier et Clore le groupe en tête.
  - Pas de mode d'édition à part : chaque action va au brouillon (édition *place*), et la
    ligne le montre au style du brouillon des grilles (fond et barre d'accent) avec son
    signe : un retrait reste à sa place, barré, son action devient « Annuler le retrait » ;
    un ajout vient en fin de liste, son action le retire du brouillon ; le compteur
    « Brouillon n » compte chaque opération. Trois exceptions s'écrivent aussitôt, par leur
    route : la création d'un compte de service et un nouveau secret (le serveur seul fait
    le secret, l'opération n'en porte que l'empreinte ; il est montré une fois, ni gardé
    dans le cache ni dans le brouillon), et la pseudonymisation d'une personne (pas une
    opération de changeset ; irréversible, confirmée avec un motif).
  - Une action interdite reste visible, refusée par `forbidden` ou `reason` : un groupe lié
    sur un périmètre plus large que celui de l'utilisateur refuse l'ajout et le retrait de
    membres et sa clôture (« Périmètre plus large que le vôtre », `core.group.escalation`)
    et la modification de ses liaisons (`core.binding.escalation`) ; le groupe livré
    `secours` est marqué « Groupe livré », ni modifiable ni clos, ses liaisons non plus
    (`core.group.builtin`), ses membres gérés seulement par un administrateur global.
  - Un objet entièrement en lecture seule pour une même raison l'annonce en tête : quand
    toutes ses écritures sont refusées par le même motif, un `InlineAlert` de ton `warn`
    (icône de cadenas) en haut du panneau dit la raison en une phrase, avec le code de la
    règle en `CodeBadge` (« Lecture seule : ce groupe est lié sur un périmètre plus large
    que le vôtre. », `core.group.escalation` ; « Groupe livré : seuls ses membres se
    gèrent, par un administrateur global. », `core.group.builtin`). Chaque action garde
    son refus propre (`reason` : aspect désactivé, focalisable, motif en infobulle au
    survol et au focus, M14) ; l'encart ne les remplace pas, il évite de devoir survoler
    chaque bouton pour comprendre que rien ne s'écrit.
  - L'identité choisie : état (`StatusBadge`) et actions Désactiver, Révoquer les
    sessions ; en lecture, ses groupes kartenn avec « via » (direct, ou le groupe de l'IdP
    qui l'y fait entrer), ses droits effectifs (rôle, périmètre, groupe qui le donne) et
    « Groupes de l'IdP lors de sa dernière connexion » (`last_login_idp_groups`), sans
    date — elle n'est pas gardée, elle suivrait l'activité (005/K3 amendée ; 025,
    Q-025-1) —, avec le groupe kartenn de chacun ; une identité jamais connectée par un
    IdP (liste vide) a une ligne d'état vide à la place. La liste des identités n'a pas
    de colonne de dernière connexion (non servie par `GET /v1/identities`).
  - Le rôle choisi : permissions, une par ligne (libellé à gauche, `CodeBadge` du nom servi
    à droite, action Retirer), « Ajouter une permission » ; puis les groupes qui le
    portent, avec leur périmètre, en lecture.
  - L'audit (`/admin/audit`) : `DataGrid` du journal, du plus récent au plus ancien, page
    par page, au présent quelles que soient les dates de la page (le journal n'en prend
    pas), filtres typés dans l'URL (période en jours, événement, acteur, objet).
    L'événement choisi (`/admin/audit/:id`, les filtres gardés) se lit dans l'onglet
    Détail, retrouvé parmi les pages que le cache tient (l'API n'en sert aucun seul).
    « Exporter (NDJSON) » enregistre la même recherche (`Accept: application/x-ndjson`)
    dans un fichier écrit au fil de sa réception (stockage privé de l'origine, OPFS),
    sans que la page le tienne entier, puis remis au navigateur comme téléchargement ;
    sans OPFS (fenêtre privée, stockage qui refuse le fichier), repli sur le blob du
    navigateur, qui le tient entier (en mémoire ou sur disque, à sa guise) ; un corps
    coupé, ou un stockage plein en cours d'écriture, ne laisse aucun fichier. L'acteur se
    filtre parmi les identités, par son nom, pour qui a `core.rbac.read` global ; sans ce
    droit, par son identifiant collé, et le panneau le montre copiable, sans lien vers
    l'identité : aucune lecture refusée (chacune serait journalisée `denied`).
  - Les imports de l'utilisateur (`/imports`, espace `changes`) : l'import choisi
    (`/imports/:id`) se suit dans l'onglet Détail, son état relu chaque seconde tant que
    sa tâche le trie, le tient prêt ou le joue (aucun événement du flux ne le dit) ; tri
    en échec avec ses violations par rang d'élément ; rapport des lots. « Reprendre » et
    « Annuler l'import » (confirmé : un import annulé ne reprend pas) s'écrivent aussitôt
    par leur route : ni l'un ni l'autre n'est une opération de changeset.
- **Hôte des plugins** : composants hôtes de la 007 (`ExtensionElement`, `PluginView`)
  repris dans le cadre ; vue de plugin sous son espace.

## Catalogue des écrans (planche des squelettes, 2026-10-23)

Inventaire validé sur la planche des squelettes (données fictives, plages de
documentation). Légende de l'édition : *place* = en place, vers le brouillon (Ctrl+Entrée
applique) ; *form* = panneau d'édition de la sorte dans le panneau droit (`EditPanel`), ou dialogue ; *menu* = action « ⋯ » à cibles valides ;
*glisser* = arbre à parent déclaré ; *lecture*.

### Cœur

| Écran | Route | But | Édition | Codes notables |
|---|---|---|---|---|
| Accueil | `/` | tableau de bord : compteurs de `GET /v1/stats`, tuiles `widget` | lecture | — |
| Topographie | `/topology`, `/topology?node=<id>` | arbre des préfixes d'un domaine, contenu du nœud choisi, « + » sur un nœud | place (usage, nature, propriétés) ; valeur par le brouillon, arbre relu | `core.prefix.duplicate`, `core.prefix.unaligned`, `core.address.outside_network`, `core.range.overlap` |
| Listes des collections | `/domains`, `/prefixes`, `/ranges`, `/addresses`, `/entities`, `/sites` | `DataGrid` par collection, dans l'ordre de la clé servi par l'API, sans tri de colonne (Q-021-25), filtres = paramètres de l'API (`domain`, `value`, `within`, `first`, `nature`, `usage`, `slug`, `parent`, `prop.<clé>`, `:between`, `:exists`) | place ; création en form ; parent d'entité ou de site par menu | `core.slug.duplicate`, `core.anchor.cycle`, `core.domain.immutable`, `prop.assignment.invalid_value` |
| Fiche d'objet | `/:collection/:id` | attributs, propriétés résolues, leur source (Q-021-23) et leur explication, lacunes de l'objet au-dessus d'elles, occupation, contenu, historique, anomalies, relations, onglets de plugins ; onglets sans compte (Q-021-26) | place, form | `prop.assignment.required`, `prop.resolution.expected_mismatch`, `core.anchor.in_use`, `precondition-failed` |
| Historique | `/:collection/:id?tab=history` | versions bitemporelles, motif du changeset (lien vers lui) et auteur tel que le serveur le nomme (« personne #… » une fois pseudonymisé, Q-021-29, 30), comparaison de deux versions ; grille empilée sous un conteneur étroit | lecture | `changeset.operation.no_version` |
| Création, modification | form sur toute liste | plusieurs champs d'un coup, même contrat que l'édition en place | form | `core.addr.syntax`, `core.range.bounds` |
| Anomalies et lacunes | `/anomalies`, `?tab=gaps` | avertissements des règles et propriétés attendues manquantes | menu (acquitter, motif) | codes des règles du cœur et des modules |
| Propriétés déclarées | `/property-declarations` | catalogue des propriétés | form (administration) | `prop.declaration.invalid` |
| Changesets et différentiel | `/changesets`, `/changesets/:id` | différentiel, opérations, violations, sections des modules, actions de revue ; actions de plugins sur le type `changeset` | menu | `changeset.approval.self`, `core.review.operation` |
| À instruire | `/proposals` | propositions que l'utilisateur peut valider ; « Instruire dans Flux » sur les demandes de flux | menu | `motive-required`, `changeset-refused` |
| Brouillons | panneau, `/drafts`, `/drafts/:id` | opérations, simulation, soumission en lot avec un motif, liste et reprise des brouillons | form | codes de la simulation, `draft-limit`, `changeset.approval.self.missing` |
| Imports | `/imports`, `/imports/:id` | lot par morceaux, tri, lancement, rapport | form | `invalid-import` |
| Administration | `/admin/groups`, `roles`, `identities`, `accounts`, `issuers`, `audit`, `observability`, `about` | droits par groupes (025), périmètres, journal d'audit ; permissions servies avec libellé | form | `core.group.escalation`, `core.binding.escalation`, `core.group.builtin`, `audit.chain.broken` |

### VLAN, écrans du cœur (espace `network` ; amendé par la 026)

Le VLAN est un objet du noyau depuis la 026 (D18 amendée) : ces écrans sont des écrans
du shell, plus un plugin ; leurs routes quittent `/x/vlan/` pour celles du cœur, fixées
par la maquette de la 026 (tâche 6). Les codes sont ceux du cœur.

| Écran | Route | But | Édition | Codes notables |
|---|---|---|---|---|
| VLAN | `/vlans`, `/vlans/<id>` | trouver un VLAN, VID libres, créer sans collision ; onglet « Interfaces » (plugin Machines) | place, form | `core.vlan.vid_duplicate`, `core.vlan.vid_out_of_range` |
| Groupes de VLAN | `/vlan-groups`, `…/<id>` | groupes par ancre, plage de VID | form ; ancre par glisser | `core.vlan.group_anchor` |
| Onglet VLAN d'un préfixe | `/prefixes/:id?tab=vlan` | VLAN porté par un réseau ; panneau de résumé | place | `core.vlan.prefix_not_network`, `core.vlan.site_mismatch` |
| Tuile | Accueil | groupes les plus remplis | lecture | — |

### Plugin Machines (espace `hosts`)

| Écran | Route | But | Édition | Codes notables |
|---|---|---|---|---|
| Machines | `/x/machines/machines`, `…/<id>` | inventaire, hébergement, propriétaire, adresses principales | place, form | `machines.name.duplicate`, `machines.host.invalid` |
| Fiche et interfaces | `…/machines/<id>` (fiche en sections : attributs, interfaces, hébergées, ajout ; tâche 18a) | interfaces, VLAN, adresses rattachées | place, form | `machines.mac.duplicate`, `machines.address.vlan_mismatch` |
| Hébergement et clusters | `/x/machines/clusters` (`TreeGrid` à parent déclaré : clusters et machines sans hébergeur, page à page par `/v1/machines?host:exists=false` (A28, tâche 18f), hébergées lues à l'ouverture ; tâche 18cd), `…/<id>` (fiche : propriétaire, site, membres et hébergées) | qui héberge quoi ; déplacer une machine | glisser, Ctrl+X puis Ctrl+V, « Déplacer vers… » (au brouillon par `draft.move`) | `machines.host.site_mismatch`, `machines.host.invalid` |
| Interfaces | `/x/machines/interfaces` | recherche par MAC, adresse, VLAN (réponse à incident) | lecture | `machines.mac.invalid` |

### Plugin Politique (espace `policy`)

| Écran | Route | But | Édition | Codes notables |
|---|---|---|---|---|
| Matrice | `/x/policy/matrix?flow_type=<clé>` | permis entre environnements pour un type de flux (lignes : source, colonnes : destination ; croix de survol et pointes de sens de `MatrixGrid` sur les bordures de la croix) ; effet simulé en pied de matrice (cellules de cette matrice sur celles du brouillon, flux non conformes à cette matrice) et dans le panneau du brouillon, qui peut toucher les matrices de plusieurs types de flux (cellules changées avec leur type de flux, source → destination, avant et après ; puis effet simulé : comptes de tout le brouillon, un `InlineAlert` qui dit le nombre de flux qui deviennent non conformes à la matrice de leur type, et ces flux groupés par type de flux — une section titrée par le libellé du type, avec son compte et son `ExpandableGrid`, pour chaque type dont le brouillon change la matrice, aucun flux d'un type non touché ; source et destination dans le panneau, service (par sa clé) et code de la règle qui les refuse en plus dans la vue agrandie, sans colonne de type, redondante dans le groupe) | place, vers le brouillon du shell (`policy.matrix.set` avec `if_match`) | `policy.matrix.stale`, `precondition-failed` |
| Règles et motifs | `/x/policy/rules`, `rules/<id>`, `rules/new`, `?tab=patterns` | règles hors matrice et motifs | form | `policy.text.missing` |
| Catalogue | `/x/policy/catalogue/<collection>/<id>` | objets de référence, une forme pour huit collections | form | `invalid-member` |
| Inférence | `/x/policy/inference`, `inference/<id>`, `inference/mismatches` | règles qui déduisent un axe, écarts ; aperçu d'une règle (route S36) | form, menu | `policy.inference.conflict`, `policy.inference.mismatch` |
| Conformité | `/x/policy/compliance` | « ce flux serait-il permis, et pourquoi ? » | lecture | `policy-query-too-large` |
| Effet d'un changement | `/x/policy/changes/<changeset>` | ce qu'un changeset ouvre, ferme, rend non conforme à la matrice ou de nouveau conforme ; action « Effet sur la politique » sur un changeset | lecture | — |
| Rapports d'audit | `/x/policy/reports`, `reports/<id>` | état de conformité à une date, listes à traiter (liste servie par `GET /v1/policy-reports`) | menu (lancer) | `conflict` |
| Tuile | Accueil | écarts d'inférence, dernier rapport | lecture | — |

### Plugin Flux (espace `flows`)

| Écran | Route | But | Édition | Codes notables |
|---|---|---|---|---|
| Flux et fiche | `/x/flow/flows`, `flows/<id>` | flux qui touchent un objet, une entité, une règle ; prolonger, déroger, clore ; onglet « Flux » sur machine et interface | menu, form | `flow.service.closed` |
| Demande | `/x/flow/request?source=<sorte>:<id>&from=<flux>` | demander un flux avec pré-vérification | form | `flow.endpoint.invalid`, `idempotency-key-reused` |
| Instruction | `/x/flow/review`, `review/<changeset>` | décider des demandes et prolongations, règle en cause sous les yeux | menu | `flow.separation` |
| Non-conformités et échéances | `/x/flow/nonconformities`, `/x/flow/flows?tab=expiring` | flux rejetés, non conformes, dérogés, à échéance | menu | `flow.verdict.denied` |
| Tuile | Accueil | à instruire, échéances J-7, mes demandes | lecture | — |

## Édition en place (REQ-021-15, 16, 17)

```mermaid
sequenceDiagram
  participant U as Utilisateur
  participant G as DataGrid (020)
  participant H as Écran hôte
  participant D as Brouillon (SDK)
  participant Q as QueryClient (SDK)
  participant S as Serveur
  U->>G: Entrée/F2, saisie, Entrée
  G->>H: commit(row, column, value)
  alt par défaut
    H->>D: draft.add(opération)
    H-->>G: état « en brouillon »
  else Ctrl+Entrée (appliquer maintenant), motif saisi ou générique
    H->>Q: setQueryData(clé, valeur) [présent seulement]
    H-->>G: état « en attente »
    H->>S: PATCH ?approval=self, If-Match (motif)
    alt 200
      S-->>H: objet, ETag
      H->>Q: setQueryData + invalidations (X24)
    else 202
      S-->>H: changeset en attente
      H->>Q: retour à la valeur lue
      H-->>G: état « en revue »
    else 412
      H->>Q: invalidate, relecture
      H-->>G: valeur actuelle + saisie gardée (dialogue de fusion)
    else 422 / 403
      H->>Q: retour à la valeur lue
      H-->>G: erreur avec codes, saisie gardée
    end
  end
```

- Éditabilité d'une cellule : `rights.can(<X.edit du type ou prop.<clé>.edit>)`
  (`/v1/me`, REQ-007-20, verbes de la 024) **et** contexte au présent **et** attribut
  modifiable au contrat (schéma du `PATCH`) ; sinon pas d'éditeur, infobulle qui nomme
  la permission manquante (REQ-021-37). Ctrl+Entrée n'est offert qu'avec `X.approval.self` ;
  sans lui, l'édition va au brouillon et l'infobulle de Ctrl+Entrée nomme la permission.
- Opération du brouillon : format `Operation` du contrat (W10, inchangé) ; l'objet garde
  sa version lue comme `expected`.
- Validation locale par les types du contrat ; la validation métier reste la simulation
  du brouillon ou la réponse 422.
- Onglet Propriétés d'une fiche (tâche 12h, Q-021-19, Q-021-21) : la cellule de valeur
  s'édite comme une autre ; au brouillon, `assign_property` (vidée, `unassign_property`),
  gardée par un `expect` de la version lue (un par objet dans le brouillon, hors compteur
  et hors liste, retiré avec la dernière opération de son objet) ; appliquée,
  `properties` du `PATCH` de la sorte sous `If-Match` ; valeur vérifiée par le type de sa
  déclaration, jamais plus strictement que le serveur (longueur en NFC, bornes, date,
  FQDN plus lâche qu'UTS #46, clé de la liste fermée ; le motif reste au serveur). Une valeur
  héritée devient valeur propre de l'objet, qui la surcharge : le pied de la grille le dit
  avant l'envoi (« surcharge la valeur héritée de <source> », origine lue dans
  l'explication), et le statut poli à l'ouverture de l'éditeur ; vider une valeur propre la
  retire, l'héritage reprend. Sans éditeur, avec pourquoi : valeur masquée, calculée
  (inférée, sans affectation), d'un type qui ne se saisit pas (référence, ensemble), d'une
  sorte dont le `PATCH` n'écrit pas de propriété (VLAN, groupe de VLAN), ou sans
  `prop.<clé>.edit`.
- Colonnes de propriétés d'une liste (tâche 12i, Q-021-18) : aucune par défaut ; le
  sélecteur « Colonnes » de la grille propose chaque propriété déclarée pour la sorte de la
  liste (porteuses vides ou la nommant), par son libellé, sa clé sans libellé ; le choix
  des colonnes de la vue (propriétés comprises) est gardé par vue et par utilisateur, en
  `localStorage` sous l'identité (`kartenn.view.<identité>.<vue>.columns`), effacé à la
  déconnexion comme les objets récents. Une colonne choisie lit les propriétés résolues de
  ses lignes (`/v1/<sorte>/{id}/properties`, le cache de l'onglet et de la colonne VLAN),
  pour les lignes en vue et un écran autour, quelques-unes à la fois ; ses cellules
  s'éditent selon les règles de l'onglet ci-dessus (même composable), sans éditeur tant
  que la valeur n'est pas lue.
- Topographie (tâches 12a, 12f2) : l'arbre et la grille du contenu du nœud choisi sont une
  seule édition (`useNodeEdit`, la grille du contenu y joint ses lignes) : une cellule en
  brouillon, en attente, en revue ou refusée l'est dans les deux, une seule ligne du motif
  à la fois, sous la grille où Ctrl+Entrée l'a demandée (fermée si cette grille part),
  l'écriture à la version que cette grille a lue, et un 412 relit les deux. Une
  cellule de l'arbre dit, comme celle d'une liste, pourquoi elle n'a pas d'éditeur ou est
  en revue (sa description et son infobulle), et le pied de l'arbre le montre ; la cellule
  du nœud n'en a pas (sa valeur ne s'édite pas en place, 021/A20).

## Déplacements dans les arbres (REQ-021-17, 32 à 34)

- **Parent déduit** (préfixes, D34) : `parentMode: 'derived'`, aucun déplacement. Changer
  la place d'un préfixe = modifier sa valeur par le brouillon (le domaine est immuable :
  pas de « Changer de domaine »). L'arbre au présent n'est jamais retouché
  par le client : il est relu après application (invalidation, X24), dans les seuls
  domaines que nomme l'événement `changes` (A40 : le domaine d'une lecture d'enfants se
  déduit du cache, `roots` du domaine puis enfants de parent en parent, ou corps du
  préfixe ; inconnu ou aucun domaine nommé, comme une écriture propre : tous les
  arbres) ; l'aperçu du
  brouillon est un arbre distinct, marqué « aperçu », construit à partir du différentiel
  de la simulation (`POST /v1/changesets?simulate=true`), jamais d'un calcul CIDR local.
- **Parent déclaré, par glisser** : hébergement d'une machine (machine ou cluster) et
  ancrage d'un groupe de VLAN seulement. **Par menu seulement** : entités et sites,
  « Changer de parent… » (`Combobox` des cibles valides, refus `core.anchor.cycle`).
- **Parent déclaré** : `parentMode: 'declared'` ; `canMove(nœud, cible)` du shell, dans
  l'ordre, rend le premier refus :
  1. cible = nœud ou descendant connu (ancêtres de la cible dans le cache) → « cycle » ;
  2. type de la cible absent des types de parent admis pour le type du nœud (table tirée
     du contrat au build, comme `filters.ts`), ou nature de la cible qui n'est jamais
     parent (`PARENT_KINDS` : une machine `container` ou `appliance`) → « parent
     incompatible » ;
  3. `rights.can` faux pour l'écriture du nœud ou de la cible → « droit manquant » ;
  4. contexte hors présent → « lecture datée » ;
  chaque motif porte le code de la règle serveur équivalente quand elle existe (table du
  module, par exemple `machines.host.invalid`).
- **Après un dépôt accepté** : opération de changement de parent ajoutée au brouillon (ou
  changeset immédiat avec Ctrl+Entrée et motif) ; `moveState = 'pending'` ; **aucun**
  `setQueryData` sur les clés de l'arbre (dérogation à l'optimisme, X33) ; le nœud change
  de place seulement quand les enfants relus de l'ancien et du nouveau parent le montrent
  (réponse appliquée) ; pour un brouillon, la simulation valide marque le nœud « déplacé
  dans le brouillon » à sa place d'origine, l'aperçu montrant la nouvelle place ; refus
  (simulation invalide, 422, 403, 412) → `moveState = { refused }` avec code, nœud
  inchangé. Dans un arbre rendu par un plugin, le changeset immédiat passe par le shell
  (validé le 2026-12-11 : § « Déplacement appliqué depuis un arbre de
  plugin »).
- **Invariant** (REQ-021-34) : la garde du composant (REQ-020-32) est active dans les
  parcours ; le test de propriété de bout en bout (tâche 24) génère des suites aléatoires
  de déplacements et de modifications de valeur à graine fixée, puis lit l'arbre rendu
  (instantané d'accessibilité : niveau et valeur de chaque ligne) et vérifie la
  contenance CIDR et le parent rendu par l'API.

## Filtres, libellés, codes (REQ-021-18 à 20)

- **Filtres** : les paramètres de l'URL sont ceux de la route de liste, tels quels (un
  lien est une requête de l'API, REQ-007-22). Le modèle d'une liste est tiré du contrat
  au build, comme `dated.ts` (007) : `filters.ts` liste, par chemin de collection, ses
  paramètres de filtre, leur type (schéma) et leur domaine (`enum`, ou référence à une
  collection : site, entité, domaine, environnement). Les propriétés déclarées
  (`GET /v1/property-declarations`) s'y ajoutent à l'exécution, avec leurs listes fermées
  (016). `FilterPicker` (020) reçoit ce modèle ; les suggestions passent par le cache.
  *(Précisé par la 11p7, Q-021-27 : le shell ne lit jamais le catalogue entier pour un
  écran. Une liste, ses colonnes et l'onglet Propriétés d'une fiche lisent les
  déclarations de leur sorte, `carrier=<sorte>` (`useDeclarations`, `views/data.ts`),
  toutes leurs pages gardées, sans plafond ; la route d'une liste les précharge, et le
  préchargement d'un lien filtré les lit sous la même clé. Une clé isolée (valeur héritée
  d'un objet d'une autre sorte, qu'un héritier non porteur montre, 003 ; lacune ; `core.vlan`
  de l'onglet VLAN) se lit par `q=<clé>`, la déclaration de cette clé gardée
  (`useDeclarationsOf`). Les suggestions de clé (filtre `property` des lacunes) passent par
  `q`, préfixe de la clé ou d'un libellé (11p3) : un texte sans point demande aussi
  `q=core.<texte>`, faute de quoi « site » ne trouverait `core.site` que par un libellé
  commençant par « Site ». L'écran des propriétés déclarées lit le catalogue page à page,
  comme les autres listes.)*
- **Libellés** (spec 018) : les objets ne portent que des clés ; le dictionnaire
  `GET /v1/labels?lang=<langue>` (paramètre prioritaire sur `Accept-Language`, 018) est une
  requête du cache à clé `['v1', 'labels', langue]`, jamais périmée (`staleTime` infini),
  invalidée par l'événement `labels` du flux quand la révision qu'il nomme diffère de
  celle du dictionnaire gardé (relecture en `If-None-Match`) *(précisé à la réalisation,
  2026-10-24 : la révision n'entre pas dans la clé, sans quoi les écrans abonnés à
  l'ancienne clé ne verraient pas la nouvelle ; tâche 13 : lecture typée par le contrat,
  `reads.keyed`, hors des clés par chemin qu'un changeset invalide, et toujours au
  présent, quelles que soient les dates du contexte)* ;
  `label(kind, key, locale)` cherche le dictionnaire, puis le catalogue
  (`labels.<kind>.<key>` du shell ou du plugin), puis rend la clé ; `KeyLabel` (020)
  affiche le résultat et garde la clé accessible ; les codes restent toujours visibles.
  Un changement de libellé ne relit aucun objet.
- **Codes** : `ApiProblem` (SDK, existant) porte `type`, `violations[].rule` et
  `requestId` ; tout rendu d'erreur passe par `ErrorState`, `InlineAlert` ou `Toast` de la
  020, qui montrent ces champs en `CodeBadge`. Le code affiché est le `type` tel que servi
  (`urn:kartenn:problem:<slug>`, « Erreurs et cas limites ») ; son slug cherche la phrase
  dans l'espace `problem` du dictionnaire *(précisé à la réalisation, tâche 13 : un seul
  chemin, `web/v2/shell/src/problems/` — `useProblems()` donne la phrase et les lignes
  d'un encart, `ProblemState` l'état d'erreur d'une vue, `RefusalAlert` l'écriture
  refusée ; la page de connexion lit les seuls catalogues, faute de session)*.

## Couche de données (REQ-021-21 à 24, ADR 0037)

### Clés et fraîcheur

```ts
// @kartenn/sdk 1.0
keys.object(type, id, time)            // ['v1', type, id, null, timeKey(time)]
keys.list(path, filters, time)         // ['v1', path, null, normalize(filters), timeKey(time)]
keys.sub(type, id, sub, params, time)  // occupation, historique, explication, enfants…
timeKey({ validAt, asOf })             // { valid_at: validAt ?? null, as_of: asOf ?? null }
```

| Famille | `staleTime` | `gcTime` | Revalidation |
|---|---|---|---|
| `as_of` passé (toute requête, sauf l'historique) | `Infinity` | 30 min | jamais |
| historique d'un objet (`history`), à toute date | 0 | 5 min, 10 pages gardées au plus | à chaque lecture, en `If-None-Match` : servi `no-cache`, ses auteurs nommés au présent (Q-021-29, 021-11p5) |
| objet, présent ou `valid_at` | 30 s | 10 min | `If-None-Match`, focus, flux |
| liste (pages) | 30 s | 5 min, 10 pages gardées au plus | idem ; `placeholderData` = page précédente |
| enfants d'un nœud d'arbre | 30 s | 10 min, 100 pages gardées au plus (`roots`, `children` : `CHILDREN_PAGES`, A34) | idem |
| capacités, `/v1/me`, déclarations | 5 min | session | flux (`changeset` d'administration), focus |
| dictionnaire des libellés (`/v1/labels`) | `Infinity` par révision | session | événement `labels` |
| simulation du brouillon | 0 | 1 min | à chaque changement (débrayé) |
| brouillons (liste, brouillon) | 30 s | 10 min | `If-None-Match`, événement `draft` |
| statistiques (`/v1/stats`) | 30 s | 10 min | `If-None-Match`, événement `stats` |

- Chaque entrée garde `{ data, etag }` ; la fonction de requête envoie `If-None-Match` et,
  sur 304, rend la donnée gardée.
- **Propriétés par fenêtre** (021-11p10-c, 006/H23) : les lectures
  `reads.sub(type, id, "properties")` sans `key`, demandées dans une même fenêtre de 10 ms
  pour une même collection et les mêmes dates, partent en une requête
  `GET /v1/<collection>/properties?id=…` (200 identifiants au plus, `sdk/src/data/batch.ts`) ;
  chaque élément est rangé sous la clé de sa lecture unitaire, ses liens refaits, sans ETag
  (le lot n'en porte pas), et une réponse égale à l'entrée gardée la rend telle quelle,
  comme un 304. Une lecture seule dans sa fenêtre part par la lecture unitaire, avec son
  `If-None-Match`. Un identifiant omis par le serveur rend le 404 `not-found` de la lecture
  unitaire, jamais relu ; une lecture abandonnée quitte son lot, que seul l'abandon de
  toutes les siennes annule. Quatre lots en vol au plus (`BATCH_FLIGHTS`) : une fenêtre sans
  créneau attend, ouverte encore, et part sans ses lectures abandonnées. Un lot refusé
  repart en lot : la gigue d'un `Retry-After` se tire une fois par refus, partagée par ses
  lectures. Une colonne de propriétés ne lit qu'une fois sa première
  fenêtre donnée par la grille.
- **Interfaces par fenêtre** (021-11p10-e, 006-32b et 006-32e) : la colonne machine des
  listes d'adresses lit de même, dans le plugin machines (`plugins/machines/src/
  holders.ts`, sur le modèle de `batch.ts`, que le SDK n'exporte pas : une exportation
  serait une API des plugins) : les lectures `reads.list("/v1/interfaces", { address:
  [id] })` d'une fenêtre de 10 ms aux mêmes dates partent en une requête
  `GET /v1/interfaces?address=…` (64 adresses au plus, `page_size` 1 000, suivie jusqu'à
  sa dernière page) ; chaque interface est rangée sous la clé de la lecture unitaire de
  chacune des adresses demandées qu'elle porte (`addresses`), avec cette seule adresse,
  en une page sans suite ni ETag ; une adresse qu'aucune ne porte reçoit une page vide.
  Même lecture seule, mêmes abandons, quatre lots en vol, même lot refusé relu en lot.
  L'onglet d'une adresse et la recherche partagent cette clé.
- **Pages lâchées** (021-22f) : le partage structurel d'une liste compare chaque page à
  celle lue avant sous le même curseur (`sharePages`), jamais à celle de sa place, et une
  page sous un curseur neuf (la liste relue) garde ses lignes inchangées par leur `id` ; passé
  le plafond, la première page lâchée, les pages gardées restent les mêmes objets, leurs
  lignes avec elles (sans quoi chaque ligne d'une grille se rend à nouveau et chaque
  élément d'une colonne d'extension est recréé). La grille virtualisée (`DataGrid`) garde
  alors les lignes en vue à leur place : une page au moins (`ANCHORED_ROWS`) partie ou venue
  en tête seulement (`headShift`), la grille défilée, le virtualiseur ancre la ligne du haut
  de la fenêtre ; un tri, un filtre, une ligne créée ou retirée gardent le décalage du
  défilement.
- **Dépendants** : à chaque réponse, le SDK relève les références `{type, id}` que le
  corps montre (résumés de liés, éléments embarqués) et tient un index
  `id → clés` ; un événement qui nomme un objet invalide aussi les clés qui le montrent.
  C'est ce qui rend utile l'ETag composite (006/H19) côté client.
- **Version** : l'égalité « déjà à jour » se teste sur le champ `version` du corps, jamais
  sur l'ETag (opaque, 006/H19) ; sans `version` dans le corps, invalidation sans
  condition (relecture en `If-None-Match`, 304 si rien n'a changé).
- **Relevé de `version` par ressource** (tâche 3, contrat `openapi-v1.json` du
  2026-10-24, mis à jour par 006/H21 le même jour) :

  | Ressources | `version` dans le corps | Effet côté client |
  |---|---|---|
  | objets du cœur (entités, sites, domaines, préfixes, plages, adresses), lus par identifiant ou en page | oui (006/H21) | objet déjà à la révision de l'événement laissé tel quel, sinon relu en `If-None-Match` |
  | objets des modules (VLAN, machines, politique, flux) | oui (006/H21) | idem |
  | changesets, objet montré ailleurs (historique, explication) | non | invalidation sans condition, relecture en `If-None-Match` |
  | `Capabilities`, `Module`, `UiPlugin` | oui, mais version du logiciel, pas une révision | jamais comparée : ces lectures n'ont pas de clé d'objet |

  La comparaison n'est faite que sur une clé d'objet (`keys.object`) ; un corps sans
  `version` (serveur antérieur à 006/H21) est relu en `If-None-Match`. Les références
  d'un corps sont relevées par tout membre `id` qui porte un UUID, à toute profondeur
  (résumés `Summary`, `Reference`, `ObjectRef`, éléments embarqués, éléments d'une liste) :
  les identifiants d'objet sont des UUID uniques entre types, l'index se passe donc du type.

### Préchargement (REQ-021-22)

- `KLink` (composant du shell sur `@kartenn/ui`) : au survol après 60 ms ou au focus,
  `queryClient.prefetchQuery` pour chaque requête de `meta.queries` de la cible ; au
  survol d'une entrée de plugin, insertion de ses `modulepreload` avec empreinte (mécanisme
  de la 007, déclenché plus tôt).
- Garde de navigation : lance les mêmes requêtes, attend au plus 100 ms, puis rend ; la
  vue affiche la donnée en cache ou un squelette.
- Listes : page suivante préchargée quand la fenêtre virtualisée approche de la fin
  (2 écrans) ; arbre : enfants d'un nœud fermé survolé.
- Le survol naît d'un mouvement du pointeur (`pointermove`), jamais de l'entrée seule :
  un lien ou une ligne qui défile sous un pointeur immobile reçoit `pointerover` et
  `pointerenter`, pas `pointermove` (Chromium et Firefox), et ne lit rien (tâche 7a).
- Après le premier écran, `requestIdleCallback` précharge les entrées des plugins (007).

### Flux d'événements (REQ-021-23)

- **Un flux par navigateur** : les onglets se disputent un verrou `navigator.locks`
  (`kartenn-events`) ; le détenteur ouvre l'`EventSource` et rediffuse chaque événement sur
  `BroadcastChannel('kartenn-events')` ; à la fermeture de son onglet, le verrou passe à un
  autre, qui rouvre avec le dernier curseur reçu (`last_event_id`). Repli si
  `navigator.locks` manque : un flux par onglet (Q-021-3).
- **Contrat de la 022** (design § « Contrat consommé par les clients ») : flux ouvert avant
  les premières lectures ; `ready` → `invalidateQueries()` une fois ; `changes` → objets
  nommés (version différente), listes de leurs types, dépendants ; `truncated` → toutes
  les requêtes des types et domaines nommés ; `changeset` → le changeset et
  `/v1/proposals` ; `labels` → le dictionnaire de la langue ; `draft` → le brouillon nommé
  et la liste des brouillons (un brouillon supprimé ou repris par un administrateur
  quitte l'onglet avec un avis) ; `stats` → `GET /v1/stats` ; `reset` → tout.
- **Reconnexion** : coupure réseau reprise par le navigateur (`Last-Event-ID`) ; statut
  non 200 (401, 429, 503) → `CLOSED` : le SDK vérifie la session, puis rouvre avec attente
  croissante plafonnée et aléatoire (022).
- **Doublons** : identités d'événement déjà vues ignorées (fenêtre de 1 000), révisions
  comparées à l'égalité (022, REQ-022-27).
- **Repli** : sans flux, `refetchOnWindowFocus`, `refetchOnReconnect`, et revalidation au
  `pageshow` persistant (bfcache).

### Écritures (REQ-021-16, 24)

- `sdk.write.quick({ key, patch, motive, ifMatch })` : annule les lectures de la clé,
  applique l'optimisme si présent, envoie avec `?approval=self` (024), puis rend `applied`, `proposed` (202),
  `conflict` (412, avec la relecture), `invalid` (422, violations), `forbidden`.
- Après `applied` : invalidation des objets de la réponse, de leurs collections et
  dépendants ; le flux, s'il arrive ensuite, trouve des versions égales et ne relit rien.
- `sdk.drafts` (024 § A) : `list`, `get`, `create`, `update`, `addOperations`, `remove`,
  `simulate` (débrayée, 400 ms), `submit({ approvalSelf })` ; écritures avec `If-Match`, et
  sur 412 relecture puis nouvel essai de l'ajout ; une opération remplacée à sa place
  (« Modifier » de sa ligne, `replaceInDraft` de `@kartenn/sdk/host`) part sous l'`If-Match`
  du brouillon tel que sa ligne était lu, et n'est retentée après un 412 que si cette place
  tient encore la même opération ; elle date le brouillon comme un ajout ; le brouillon
  actif d'un onglet est son identifiant en `sessionStorage`, la période de chaque brouillon aussi (le brouillon du
  serveur n'en a pas : la date de son premier ajout sous `valid_at` seul, lue avant
  l'envoi de cet ajout, ou le choix du
  pied ; `draftPeriod` de `@kartenn/sdk/host`, hors API des plugins), lue par sa simulation
  et sa soumission, au présent comme après un rechargement ; le stockage IndexedDB
  disparaît. `draft.add` (API des
  plugins) ajoute au brouillon actif, en crée un s'il n'y en a pas.
- `sdk.stats` : `GET /v1/stats` en requête du `QueryClient`, invalidée par l'événement
  `stats`.

## API des plugins (REQ-021-25 à 27)

```ts
// @kartenn/sdk 1.0 (ajouts à la 0.1, design de la 007 § SDK)
export const queryClient: QueryClient;               // @tanstack/query-core, instance unique
export const keys: KeyFactories;                      // § Clés
export const events: { subscribe(l: (e: KartennEvent) => void): () => void; state(): 'open' | 'connecting' | 'closed' };
export const write: { quick(req: QuickWrite): Promise<WriteOutcome> };
export const commands: { register(c: Command): () => void };      // palette
export const shortcuts: { register(s: Shortcut): () => void };    // portée `view`
export function label(kind: string, key: string): string;
// Sans framework (tâche 19) : un observateur tient sa requête dans le cache partagé, la relit
// quand elle est invalidée (écriture, événement du flux) et en signale chaque état.
export { QueryObserver, InfiniteQueryObserver };      // @tanstack/query-core, même instance
// Déplacements (tâches 24, 18b) : `canMove` (table des parents tirée du contrat, codes des
// règles) ; `draft.move` met le changement de parent au brouillon actif (remplace celui du
// même nœud), simule le brouillon et rend le verdict de sa propre opération (`valid` avec
// ses avertissements, `refused` avec sa règle, `unknown`) — le même que `useMoves` du shell.
// `MoveSubject` : { id, type, kind? } ; la nature de la cible, quand elle est donnée, est
// jugée par `PARENT_KINDS` (une machine `container` ou `appliance` n'héberge rien, M5 de la
// 009 : « parent incompatible », `machines.host.invalid`) ; la paire de natures reste au
// serveur. `draft.onActive` : chaque changement du brouillon actif de l'onglet (un autre,
// ou aucun : quitté, supprimé, soumis, repris ailleurs), comme `drafts.onActive` de
// l'hôte ; une marque « en brouillon » d'un plugin tombe alors (18cd).
export function canMove(node: MoveSubject, target: MoveSubject | null, env: MoveEnv): MoveVerdict;
export const draft: {
  active(): string | null;
  add(op: Operation): Promise<DraftOutcome<readonly Operation[]>>;  // saved, sinon Refusal
  move(op: Operation, node: MoveSubject): Promise<DraftMove>;
  onActive(listener: (id: string | null) => void): () => void;      // rend l'arrêt
};
// handle.styles(root, path) : un fichier du plugin, ou la feuille partagée du shell
// nommée par son spécifieur (`@kartenn/ui/style.css`), dans l'ordre des appels.
```

### Contexte et porte d'écriture (REQ-021-29, Q-021-12, Q-021-36 ; tâche 21g)

Le contexte que le shell pousse aux plugins porte la largeur du cadre à côté de la
période, et la porte d'écriture du shell est une fonction du SDK, la même pour le shell et
pour les plugins :

```ts
// La classe de largeur du cadre (020, « Adaptation à la largeur ») : compact < 600 px,
// narrow de 600, standard de 1024, wide de 1280. Lue par le cadre seul, jamais par un
// plugin dans la fenêtre ; `wide` sans cadre (un test, une maquette).
export type WidthClass = "compact" | "narrow" | "standard" | "wide";
export interface Context { user: User; time: TimeContext; width: WidthClass; locale: Locale }

// La porte : rien sous `as_of` (`past`), rien sous 1024 px (`narrow`, classes `compact`
// et `narrow`), le passé dit avant la largeur ; sous `valid_at` seul, le brouillon seul.
export type WriteRefusal = "past" | "narrow";
export interface WriteGate { quickEdit: boolean; draft: boolean; refused: WriteRefusal | null }
export function writeGate(at: { time: TimeContext; width: WidthClass }): WriteGate;

export interface Command { /* … */ writes?: boolean }   // une commande qui écrit
```

- `WidthClass` est écrit au SDK comme dans `@kartenn/ui` (`components/layout.ts`), les
  mêmes quatre noms : aucun des deux paquets ne dépend de l'autre, et le shell, qui passe
  l'un pour l'autre (`frame/width.ts`, `writesOf`), ne compile plus s'ils divergent.
- `context.width` change à chaque franchissement d'un seuil (`context.subscribe`), comme
  `context.time` à chaque navigation ; `resetContext` (déconnexion) ne la touche pas : la
  fenêtre n'a pas changé.
- `writeGate(context.get())` est ce qu'un plugin lit avant d'offrir une écriture et relit
  au moment de l'envoyer (`draft.add`, `draft.move`, `write.quick`) ; `writesOf` du shell
  l'appelle, une seule règle. Refusée par `narrow`, l'écriture reste visible et dit
  pourquoi (bouton refusé avec sa raison, note à la place du formulaire, cible d'un
  déplacement refusée), comme `c` et `e` du shell ; une raison durable (droit manquant,
  cycle, parent incompatible) se dit avant la porte (REQ-021-37, tâche 21h). Sous `past`
  ou hors du présent, le plugin garde ce qu'il faisait (W9).
- Le SDK ne refuse pas lui-même l'appel d'écriture : comme pour la période (W9), la porte
  se lit dans l'interface, le serveur reste seul juge du droit ; la largeur n'est pas une
  règle de sécurité.
- `Command.writes: true` : la palette passe la commande par la porte. Sous `narrow`, son
  entrée reste et son exécution dit le motif (`edit.why.narrow`, par une notification du
  cadre) sans appeler `run` ; sous `past`, l'entrée n'est pas offerte (comme les commandes
  « Créer » et « Modifier » du shell). Une commande sans `writes` n'est pas touchée.

Manifeste (ajouts) :

```json
{
  "name": "vlan", "version": "1.0.0", "module": "vlan",
  "sdk": "^1.0.0", "ui": "^1.0.0", "framework": "^3.5.0",
  "space": "network",
  "views": [{ "element": "k-vlan-groups", "label": "vlan.nav.groups", "icon": "vlan", "go": "v" }]
}
```

- `framework` : plage de `vue` (`^3.5.0`) ; un plugin sans framework
  ne déclare pas `framework`, ni `ui` s'il n'importe pas `@kartenn/ui` et n'en lie pas la
  feuille (le plugin d'exemple la lie : `ui` le protège d'un changement de ses classes).
- `go` : lettre de navigation `g` + lettre proposée, refusée si elle est prise.
- Import map servie (exemple, empreintes omises) :

```json
{ "imports": {
    "@kartenn/sdk": "/assets/sdk-<hash>.js",
    "@kartenn/ui": "/assets/ui-<hash>.js",
    "vue": "/assets/vue-<hash>.js" },
  "integrity": { "/assets/sdk-<hash>.js": "sha384-…", "/assets/ui-<hash>.js": "sha384-…", "/assets/vue-<hash>.js": "sha384-…" } }
```

  La feuille `@kartenn/ui/style.css` est liée par `index.html` (`<link rel=stylesheet
  integrity data-kartenn-sheet="@kartenn/ui/style.css">`) ; les plugins tiers en racine
  d'ombre la lient par `handle.styles(root, "@kartenn/ui/style.css")`, qui reprend l'URL et
  l'empreinte de ce lien (feuille déjà en cache), puis leur propre feuille. Un `<link>` ne
  se déplace pas dans la racine : déplacé, il serait relu, ses règles absentes entre-temps.
- Hôte d'un plugin de première partie : l'élément personnalisé monte une application du
  framework dans son DOM léger, avec le `QueryClient` du SDK et le contexte ; il la démonte
  à `disconnectedCallback`. Forme tirée de la 18ca (A23), écrite dans le plugin Machines
  (`src/host.ts`, `src/data.ts`) sans rien qui le nomme, à déplacer telle quelle dans
  `@kartenn/ui` avant la 017-2 :

  ```ts
  // host.ts — un hôte par plugin ; index.ts : host.define({ name, elements: {
  //   "machines-column": host.element(MachineColumn), … } })
  const host = pluginHost();
  host.element(component): CustomElementConstructor; // racine : props { object, row }
  host.define(definition): PluginHandle;               // definePlugin, handle gardé
  useHosted(): { element, context /* shallowRef */, queryClient, t };
  useTexts(); usePresent(); useClose();                // textes du handle, W9, kartenn-close
  // data.ts — observateurs du SDK, pas de VueQueryPlugin
  useRead(() => reads.object(…) | null): ShallowRef<{ data, error, pending }>;
  useList(() => reads.list(…) | null): { state: ShallowRef<{ items, error, pending,
    previous, more, fetching, pages }>, next(), retry() };
  useReads(() => [reads.sub(…), …]): ShallowRef<Read[]>;   // un observateur par lecture
  useLists(() => [reads.list(…), …]): { states: ShallowRef<List[]>, next(i?), retry(i?) };
  // next() de useLists : chaque liste qui a une page suivante, ni en lecture ni refusée ;
  // next(i), retry(i) : la seule liste de rang i (les enfants d'un nœud d'arbre, 18cd)
  useNotified((changed, live) => store): () => store;  // Names, lus quelques-uns à la fois
  ```

  - **Cycle** : montage et démontage une microtâche après `connectedCallback` et
    `disconnectedCallback`, jamais pendant l'appel (l'élément est connecté pendant le
    rendu du shell : une application montée là viderait les rappels du shell au milieu de
    son correctif) ; un élément déplacé dans l'arbre garde son application ; déconnecté,
    il cesse aussitôt de suivre le contexte. `object` et `row` sont des propriétés
    réactives (reprises si posées avant la définition).
  - **Contexte** : `context.subscribe` du SDK dans un `shallowRef` ; les lectures se
    replacent aux dates du contexte quand elles changent ; `t` relit la langue.
  - **Identifiants** : `app.config.idPrefix` propre à chaque application (`useId` compte
    par application ; sans préfixe, deux éléments et le shell se répéteraient).
  - **Portail** : `providePortalTarget("#k-layers")`, la couche du cadre du shell
    (`body` sans elle) ; les liens sont des `<a href>`, sans `provideLink` (le composant du
    routeur n'est pas partagé), suivis par `ExtensionElement`.
  - **Feuille** : aucune ; mise en page par `Stack` et `Cluster` (A23).
  - **Erreurs** : `app.config.errorHandler` les écrit dans la console, nommées par
    l'élément ; seules celles de la création restent confinées par `ExtensionElement`.
  - **Poids** : `web/v2/tools/plugin-size.ts` construit le plugin en mémoire et pèse son
    `index.js` (gzip -9, ≤ 50 Ko, modules de l'import map importés, jamais embarqués,
    aucune feuille émise) ; lu par `test/package.test.ts` du plugin, donc par
    `k-web2-check`.
- **Liens d'un plugin** (tâche 18a) : un plugin écrit des `<a href>` ordinaires ; l'hôte
  d'une extension (`ExtensionElement`, tous les points) suit par le routeur du shell, sans
  recharger la page, le clic gauche sans modificateur sur un lien de même origine dont le
  chemin est une route du shell (le contexte daté reporté comme pour tout lien) ; l'hôte
  d'une action ferme alors son dialogue. Restent au navigateur : un clic avec Ctrl, Méta,
  Maj ou Alt, ou d'un autre bouton ; un lien `target` autre que `_self` ou `download` ;
  une autre origine ; un chemin qu'aucune route ne sert (`/v1/…`, `/plugins/…`) ; un pur
  ancrage de la page (`#x`, même chemin et même requête) ; un clic déjà annulé par le
  plugin. La vue d'un plugin recrée son élément à chaque chemin sous `/x/<plugin>/<id>/`
  (ses fiches), et le garde quand seule la requête change : l'élément relit la requête au
  retour arrière (`popstate`). Le SDK n'offre pas encore de navigation ni de requête de la
  vue : un plugin change la requête en suivant un lien (à trancher : `navigate`,
  `context.route` au SDK).

### Déplacement appliqué depuis un arbre de plugin (tâche 24f)

*Proposé le 2026-11-14, à valider par l'utilisateur ; rien n'en est implémenté.* Les
formes ci-dessous suivent les recommandations des questions Q-021-31 à 35
([`decisions.md`](decisions.md), « Questions du 2026-11-14 ») ; chaque question dit ce
qu'une autre option changerait ici. Arbitrage de départ : Q-021-16 (2026-11-11), l'écriture
passe par le shell pour le compte du plugin.

**Constat** (code de main `337fdae9`) :

- Le SDK 1.0 offre déjà aux plugins des écritures que le shell ne voit pas passer :
  `write.quick` (`PATCH ?approval=self`, motif fourni par l'appelant),
  `changesets.submit`, `drafts.submit`, et le client `api` (`post`, `patch`) ; REQ-021-25
  les veut (« aides d'écriture », « soumission »). « Un plugin n'envoie pas de changeset »
  (W10 selon la 18b) est une convention des plugins de première partie, ni un contrat du
  SDK ni une frontière : un plugin est du code de confiance, dans le document, avec la
  session de l'utilisateur (REQ-007-10, ADR 0025) ; aucune API du même document ne
  l'empêche d'appeler `fetch` sur l'API.
- Aucun arbre ne sait dire « appliquer maintenant » d'un dépôt : l'intention `MoveIntent`
  du `TreeGrid` (020, « Contrat de déplacement ») n'a que `node` et `target`. Dans le shell,
  l'application immédiate d'un déplacement n'existe que par « Changer de parent… » du
  panneau d'édition (`useMoves` de `views/edit/moves.ts` : `now`, motif du panneau,
  `changesets.submit` avec `approvalSelf`, version lue en `expected`).
- `HostingTree.vue` (18cd) met chaque dépôt au brouillon par `draft.move` ; son opération
  `machines.update_machine` ne porte pas de version (aucune garde).

**Geste** (`@kartenn/ui`, Q-021-34) : `MoveIntent` gagne `now?: true`. Au clavier, après
Ctrl+X, Ctrl+Entrée sur la cible (au lieu de Ctrl+V) ; dans « Déplacer vers… »,
Ctrl+Entrée dans la liste des cibles, ou l'action « Appliquer maintenant » à côté de
« Déplacer ». Un dépôt au pointeur va toujours au brouillon : le pointeur seul atteint
l'application immédiate par « Déplacer vers… » (WCAG 2.5.7 y pourvoit déjà). La région
d'état de l'arbre dit « demandé, à appliquer maintenant ». Le composant n'écrit rien : il
transmet l'intention, comme aujourd'hui.

**API** (`@kartenn/sdk`, Q-021-31) : une entrée à part, à côté de la modification rapide ;
`draft.move` est inchangé.

```ts
export const write: {
  quick(req: QuickWrite): Promise<WriteOutcome>;
  // Le changement de parent `op` de `node` sous `target` (`null` : aucun parent), appliqué
  // tout de suite par le shell après son propre dialogue du motif ; jamais optimiste.
  move(op: Operation, node: MoveSubject, target: MoveSubject | null): Promise<MoveNow>;
};
export type MoveNow =
  | { kind: "applied"; changeset: string | null; warnings: readonly Violation[] }
  | { kind: "proposed"; changeset: string | null; review: string; reason: PendingReason | null }
  | { kind: "cancelled" }                                   // dialogue refermé : rien envoyé
  | { kind: "unoffered"; why: "gesture" | "operation" | "approval" | "host"; permission?: string }
  | { kind: "refused"; verdict: Extract<MoveVerdict, { ok: false }> } // contrôle du SDK
  | Refusal<Submission>;                                    // 412, 422, 403, réseau
```

**Contrôles du SDK**, dans l'ordre, avant tout dialogue ; le premier qui échoue rend son
issue, et rien n'est demandé ni envoyé :

1. *Geste* : une activation transitoire de l'utilisateur en cours
   (`navigator.userActivation.isActive`, WHATWG HTML, « Tracking user activation ») —
   la touche ou le clic du
   geste ; sinon `unoffered: gesture`. Un plugin n'ouvre pas le dialogue de lui-même.
2. *Opération* : exactement le changement de parent de `node` vers `target` — `op` égal au
   nom de l'opération de `PARENTS[node.type].via` (table tirée du contrat), `id` = `node.id`,
   le seul membre du parent en plus (`host`, `parent`, `anchor`), qui désigne `target`
   (ou `null`) ; sinon `unoffered: operation`. Le geste ne fait passer aucune autre
   écriture.
3. *Cible* : `canMove(node, target, env)` du SDK, avec les droits et le présent du contexte
   (sans les ancêtres, que seul l'hôte de l'arbre a lus : le cycle reste à son contrôle et
   au serveur) ; refus → `refused`.
4. *Droit d'appliquer* : `<type>.approval.self` du nœud (dérivé comme `writeRight` de
   `data/moves.ts`) ; sans lui `unoffered: approval`, avec la permission. Le plugin met
   alors le déplacement au brouillon (`draft.move`) et dit la permission, comme l'édition
   en place sans `X.approval.self` (§ « Édition en place »).
5. *Hôte* : aucun shell branché (`writeHost.onAsk` absent, un plugin hors du shell) →
   `unoffered: host`.

**Dialogue du shell** (Q-021-32) : `writeHost.onAsk(handler)` de `@kartenn/sdk/host`
(comme `draftHost.onAdd`, hors du contrat semver) ; le shell y branche un dialogue modal
(`Dialog` et `CommitForm` de `@kartenn/ui`, calque `#k-layers`) :

- titre « Appliquer maintenant le déplacement » ; la phrase « <nœud> sous <cible> » écrite
  par le shell à partir de ses propres lectures (`reads.object` des deux identifiants,
  sorte par `label`), jamais d'un texte du plugin ;
- motif prérempli « Déplacer <nœud> sous <cible> » (comme `edit.motiveQuick` de la
  modification rapide), modifiable, requis ; « Appliquer » (Entrée, Ctrl+Entrée) envoie ;
  Échap, la croix ou « Annuler » rendent `cancelled` ;
- le focus revient à l'élément qui l'avait à l'ouverture (la ligne de l'arbre du plugin) ;
- un seul dialogue à la fois : une demande pendant qu'un dialogue est ouvert rend
  `unoffered: gesture`.

**Envoi** (SDK, une fois le motif rendu) : la garde `expect` de la version lue (Q-021-21 ;
lue par identifiant comme `versionOf` de `useMoves`, jamais envoyée sans elle) puis
l'opération, `POST /v1/changesets?approval=self` sous une clé d'idempotence propre au
geste ; aucune écriture du cache avant la réponse (X33). Appliqué : l'objet et toutes les
listes invalidés et relus avant la réponse (`submitted`, X24), le nœud est où ses lectures
le montrent. 202 : rien n'a bougé, `proposed` avec sa raison
(`changeset.approval.self.missing`, `changeset.approval.self`, REQ-024-13). 412 (version
changée depuis la lecture), 422, 403, réseau : `Refusal` avec ses violations et leurs
règles.

**Plugin** (`HostingTree.vue`) : `onMove` d'une intention `now` appelle `write.move` ; le
nœud est « en attente » (`moveState: 'pending'`) du geste à l'issue, dialogue ouvert
compris ; `cancelled` le rend à l'état normal sans rien dire ; `applied` dit le
déplacement et ses avertissements avec leurs codes ; `proposed` dit « proposé en revue »,
la raison et son code, et le lien du changeset ; un refus laisse le nœud à sa place,
`{ refused }` avec le code ; `unoffered: approval` passe par `draft.move` (ci-dessus).

```mermaid
sequenceDiagram
  participant U as Utilisateur
  participant T as TreeGrid (plugin)
  participant P as Plugin
  participant K as SDK
  participant H as Shell (dialogue)
  participant S as Serveur
  U->>T: Ctrl+X, Ctrl+Entrée sur la cible
  T->>P: move({ node, target, now })
  P->>K: write.move(op, node, target)
  K->>K: geste, opération, canMove, approval.self
  K->>H: onAsk(node, target)
  H-->>U: dialogue du motif (mots du shell)
  P-->>T: moveState « en attente »
  alt Appliquer
    H-->>K: motif
    K->>S: POST /v1/changesets?approval=self (expect, opération)
    S-->>K: 200 / 202 / 412 / 422 / 403
    K-->>P: applied (listes relues) / proposed / Refusal
  else Annuler
    H-->>K: aucun motif
    K-->>P: cancelled (rien envoyé)
  end
```

**Ce que ce n'est pas** (Q-021-33) : une garantie du *parcours* offert par le SDK, non un
cloisonnement. Elle tient contre l'erreur d'un plugin honnête (un changeset sans geste,
sans motif, ou une autre écriture sous le nom d'un déplacement) et donne au motif du
journal la parole de l'utilisateur ; elle ne tient pas contre un plugin hostile, qui garde
la session (REQ-007-10) : la défense reste l'installation par l'exploitant, l'empreinte
SRI et la CSP (ADR 0025). Les autres écritures du SDK (REQ-021-25) restent offertes.

**Versions** (Q-021-35) : avant le gel, aucune compatibilité à garder ; `SDK_VERSION`
et la version de `@kartenn/ui` restent `1.0.0`, les ajouts (`write.move`, `MoveNow`,
`MoveIntent.now`) notés au CHANGELOG ; les plages des manifestes (`^1.0.0`) ne changent
pas. ADR 0038 n'est pas touchée (le partage de `@kartenn/ui` et ses plages gardent leurs
règles) ; ADR 0025 non plus (le code de confiance est la prémisse de Q-021-33).

## Budgets (REQ-021-30)

Projet Playwright `budgets` de `bench-web` (`web/v2/e2e/budgets.config.ts`, contre
`serve.sh budgets` : kartenn-server en release, `kartenn-bench seed`), Chromium, CPU
ralenti ×4 par CDP, jeu à 10⁶ objets, tâches périodiques du serveur coupées (leurs
écritures après le chargement invalideraient les arbres mesurés, 22a) ; le protocole des mesures est celui de
`web/v2/e2e/bench/measure.ts` (bancs de `@kartenn/ui`, prototype D-1). Les seuils de trames perdues, de flèches et de mémoire viennent du
prototype D-1 (sans ralenti : 0,2 % de trames perdues, Flèche bas p75 ≈ 15 ms, tas de 19 à
25 Mo par écran) : 2 % et 100 ms laissent la marge du ralenti ×4 ; 64 Mo couvrent
l'écran le plus lourd et le cache de 50 navigations. Ils se resserrent après le premier
passage complet.

| Budget | Seuil | Mesure |
|---|---|---|
| Shell initial | ≤ 300 Ko gzip | `web/v2/shell/scripts/shell-size.ts` : ce que charge le document, entrée et ses imports statiques (framework, SDK, la part de `@kartenn/ui` que montre le cadre et toute sa feuille compris ; ses autres composants viennent avec le premier écran qui en use, 22r), CSS, scripts, préchargements de modules et feuilles nommés par `index.html` (fichiers d'amorce compris), chaque fichier une fois ; ni les polices, ni les entrées de l'import map que seul un plugin charge |
| Plugin | ≤ 50 Ko gzip | `web/v2/tools/plugin-size.ts` par plugin (son test de paquet, Vitest), modules partagés exclus |
| Premier écran utile | ≤ 2 s | `fetchStart` de la navigation après le rappel OIDC → première trame où les tuiles de l'accueil (`.k-home-tiles`) sont dans le document, relevée par le banc |
| Page de 100 lignes | ≤ 100 ms | `responseEnd` de la page de `/v1/addresses` demandée (sa propre ressource) → première trame où l'une de ses lignes (`data-row`) est dans le DOM (pas forcément la première : passé dix pages, le cache lâche la première et les lignes montent d'une page sous la fenêtre ; précisé par la 22a, retenu par la session principale à sa fusion le 2026-11-09), p95 de 20 pages, médiane imprimée ; lectures sans lignes (304) comptées à part |
| INP | ≤ 200 ms, p75 | Event Timing (`PerformanceObserver` `event`, `durationThreshold: 16`) sur 20 répétitions de : ouvrir un nœud, filtrer, éditer une cellule, changer d'onglet, ouvrir la palette |
| Navigation en cache | ≤ 100 ms au p75, le pire imprimé (*précisé le 2026-11-03*, A35) | clic sur un lien déjà préchargé → marque `k:view` |
| CLS | ≤ 0,05 | premier écran : `layout-shift` sans entrée récente ; chaque navigation (10) : tous les `layout-shift` de la trame de `k:view` à 1 s après, ceux qui suivent le clic de moins de 500 ms compris (témoin : un bloc de 200 px inséré exprès doit être vu) |
| Arbre de 10⁵ | ≤ 2 % de trames perdues, aucune tâche longue | défilement scénarisé de 10⁴ lignes en 20 s, soit 500 lignes/s (*précisé le 2026-11-15*, 22e-f : à 1 000 lignes/s, aucune option mesurée ne tenait 2 %, la meilleure, B1 avec B3, entre 4,3 et 5,6 % par la sonde de la 22e-d, et B3 seule 8,92 % sur le résultat fusionné de la 22e-e ; à 500 lignes/s, B3 tient entre 0,7 et 1,3 % (sonde de la 22e-d, reprises du diagnostic de la 22e-e) ; le banc ne garantit plus 1 000 lignes/s, quatre fois le protocole du prototype D-1 au lieu de huit), aller-retour sur les enfants gardés en cache (au plus `CHILDREN_PAGES` × 100 = 10⁴, A34), toutes chargées avant, aucune lecture de `/children` pendant la fenêtre (comptée) ; trames perdues = 1 − trames observées / (durée ÷ 16,67 ms), boucle `requestAnimationFrame` (protocole du prototype) ; tâches longues > 50 ms par `PerformanceObserver` |
| Flèche bas (arbre, grille) | ≤ 100 ms, p75 | 50 appuis ; du `timeStamp` du `keydown` au premier `requestAnimationFrame` après le focus attendu |
| Mémoire | ≤ 64 Mo | CDP `Runtime.getHeapUsage` `usedSize` (comme les bancs de `@kartenn/ui`) après 10⁴ lignes défilées et 50 navigations, après `HeapProfiler.collectGarbage` |
| Plugin lent | écarté à 5 s | existant |

## Migration depuis le shell actuel (bascule en un bloc, décidée le 2026-10-23)

Le nouveau shell s'écrit **en entier** à côté de l'ancien, sur `main`, puis le remplace en
un commit.

```
web/                 ancien shell, SDK 0.1, plugins, e2e : servis ; correctifs seulement
web/v2/              espace pnpm distinct (pnpm-workspace.yaml, lockfile propres) ; non servi
  sdk/               @kartenn/sdk 1.0 (repris de web/sdk)
  ui/                @kartenn/ui (020)
  shell/             nouveau shell (catalogue /_ui compris)
  plugins/           machines, example, puis policy et flow (017) ; le VLAN est au cœur (026)
  e2e/               parcours portés, captures, budgets
  stylelint.config.js
```

- **Pourquoi un espace distinct** : le SDK 1.0 et l'import map étendue (ADR 0037, 0038)
  sont incompatibles avec l'ancien shell et ses plugins ; deux paquets `@kartenn/sdk` de
  versions majeures différentes ne cohabitent pas dans un même espace pnpm.
- **Intégration continue** : `scripts/ci.sh` gagne une étape `web/v2` (Prettier, ESLint,
  Stylelint, vue-tsc, Vitest, captures, parcours) ; devenv gagne `k-web2-check` et
  `k-web2-e2e` (pendants de `k-web-check`, `k-web-e2e`, sous `k-heavy`). Les parcours du
  nouveau shell tournent contre kartenn-server avec `[web] root` et `[web] plugins_dir`
  pointés sur les builds de `web/v2/` (configuration de test), jamais en production.
- **Ancien shell** : correctifs seulement ; un correctif qui touche un comportement est
  reporté dans la liste de parité.
- **Liste de parité** (`web/v2/PARITE.md`, tâche 26) : chaque route, écran, action, point
  d'extension et parcours de l'ancien shell et de ses plugins, avec son équivalent dans
  le nouveau, son parcours porté et son état ; la bascule exige qu'elle soit entièrement
  cochée.
- **Bascule** (tâche 27) : un seul commit qui déplace `web/v2/*` à la place de `web/*`,
  branche le build dans `[web] root`, les paquets Nix et OCI (015) et `bench-web`, et
  supprime l'ancien shell, l'ancien SDK et les anciens plugins ; parcours, captures et
  `bench-web` verts sur ce commit.

| Phase | Contenu | Spec | Sortie vérifiable |
|---|---|---|---|
| 0 | Arbitrages, prototype D-1 (fait : Vue 3), ADR 0036 à 0039, outillage Claude, Stylelint, espace `web/v2/` et son étape d'intégration continue | 020 (P0), 021 (tâches 1, 25) | ADR acceptées ; `web/v2` vert en CI |
| 1 | Jetons, police, icônes, catalogue nu, maquettes E1 à E10 validées | 020 (P1 à P3) | validations consignées ; captures de référence |
| 2 | `@kartenn/ui` complet | 020 (P4, P5) | catalogue, captures, scripts APG, budgets de la bibliothèque |
| 3 | SDK 1.0 : cache, clés, préchargement, écritures, flux (après 022-9, 10), import map étendue, manifeste | 021 (P1) | tests Vitest du cache ; parcours de fraîcheur à deux navigateurs |
| 4 | Écrans du nouveau shell : cadre, référentiel, changesets et brouillon, administration, hôte des plugins | 021 (P2) | parcours portés verts dans `web/v2/e2e` ; captures ; budgets |
| 5 | Écrans VLAN du cœur (026) ; plugins Machines, exemple dans `web/v2/plugins` | 021 (P3) | parcours `vlan`, `machines`, `example` portés et verts |
| 6 | Plugins Politique et Flux dans `web/v2/plugins` (avant ou après la bascule) | 017 (amendée) | selon la 017 |
| 7 | Liste de parité cochée, puis commit de bascule | 021 (tâches 26, 27) | ancien shell supprimé ; tout vert |

- **Repris de l'existant** (copié dans `web/v2/` puis adapté) : routeur et routes,
  `rights/`, `draft/` (logique), `time/` (logique), `session`, `plugins/loader.ts` et
  `registry.ts`, i18n et ses catalogues (clés reprises), le client HTTP du SDK, les
  parcours de `web/e2e` (portés), `bench-web`, `size.mjs`. **Non repris** : `base.css`,
  `tokens.css`, `DataTable.vue`, `PagedTable.vue`, l'arbre actuel, les vues, le DOM
  impératif des plugins VLAN et Machines.

## Pile retenue (D-1 tranché le 2026-10-23 : Vue 3)

Prototype : [`docs/spikes/005-framework-web.md`](../../docs/spikes/005-framework-web.md) ;
React 19 et React Aria rejetés (poids double, tas de 116 Mo sur la table de 10⁴ lignes,
tri et filtre de 130 à 260 ms).

| Point | Retenu |
|---|---|
| Adaptateur du cache | adaptateur propre sur les observateurs de `@tanstack/query-core` (`useQuery`, `useInfiniteQuery`, `useMutation`, fin à la portée d'effets) et le `QueryClient` du SDK, dans `@kartenn/ui` (ADR 0037, amendée le 2026-10-24 : plus de `@tanstack/vue-query`) |
| Routeur et préchargement | vue-router ; `meta.queries` ; garde `beforeResolve` qui attend au plus 100 ms |
| i18n | vue-i18n (W11) : compilation des messages à l'exécution (JIT), compilateur gardé pour les catalogues des plugins, sans `eval` ni `new Function` (007 § « vue-i18n et CSP » ; arbitrage A10 du 2026-10-31) |
| Hôte de plugin | `createApp` par élément, `provide` du contexte et du `QueryClient`, démontage à `disconnectedCallback` |
| Import map | `vue` en build *runtime* de production (pas de compilateur de gabarits : CSP sans `unsafe-eval`) ; plage `framework: "^3.5.0"` |
| Données d'arbre et de grille | `shallowRef`/`markRaw` : la réactivité est portée par le cache, pas par les nœuds |
| Composants | `@kartenn/ui` : Reka UI encadré, grille maison (020, REQ-020-33) |
| D17, ADR 0011 | inchangées |

## Erreurs et cas limites

- **Message d'une erreur** (REQ-021-20, 024/M16) : une phrase courante par type de
  problème, tirée des libellés de la 018 (« L'objet a changé depuis votre lecture »), le
  code à côté en `CodeBadge` ; jamais le titre technique seul. Le code montré est celui
  que sert l'API, sans traduction : pour un problème HTTP, son `type` (RFC 9457,
  `urn:kartenn:problem:<slug>`, table de la 006, design « Erreurs » : un 412 montre
  `urn:kartenn:problem:precondition-failed`, un 503 `urn:kartenn:problem:unavailable`) ;
  pour une violation (`violations[].rule` d'un 422) ou le motif d'une 202 (`reason.code`),
  le code de la règle (`core.binding.escalation`, `changeset.approval.self.missing`). Jamais
  de code pointé inventé pour un problème HTTP (revue du 2026-10-25).
- **Brouillon supprimé, expiré ou repris** pendant que l'onglet l'a pour brouillon actif
  (événement `draft` `deleted`, ou 404) : l'onglet le quitte, avis avec le motif ;
  l'éditeur en cours garde sa saisie, proposée dans un nouveau brouillon.
- **Plafond de brouillons** (`draft-limit`) : avis qui renvoie à `/drafts` pour en
  supprimer.
- **Flux refusé (401)** pendant une session valide ailleurs : le SDK relit `/v1/me` ;
  session expirée → dialogue de reconnexion (007) ; brouillon intact.
- **Plafond de flux par identité atteint (429)** : repli sur la revalidation au focus,
  avis discret dans la barre d'état (« Mises à jour en direct indisponibles »).
- **Version absente du corps** (lecture composite) : invalidation sans condition.
- **Préchargement refusé (403)** : ignoré ; la navigation affiche le refus.
- **412 sur une cellule** : dialogue de fusion ancré à la cellule ; Échap garde la saisie
  dans le brouillon de l'éditeur. Le motif du refus s'y montre en ton d'erreur (`ko` :
  icône, bordure et fond teintés, code `core.precondition.failed`), le reste du dialogue
  restant neutre (024-11).
- **Déplacement refusé par le serveur après acceptation du client** : nœud jamais déplacé, état « refusé » avec code ; l'écart entre `canMove` et la règle serveur est consigné (table des codes à compléter).
- **Bascule hors présent pendant une édition** : l'édition en cours est annulée et sa
  saisie proposée au brouillon (avec `valid_from`).
- **Plugin qui enregistre une touche du shell** : refusé, journalisé en console, plugin
  chargé quand même.
- **Raccourci pendant une composition de saisie** (IME) : ignoré (`isComposing`).

## Alternatives considérées

- **Bascule en place, zone par zone** (recommandation initiale) : une seule application,
  mais un `main` qui mêle deux styles et un SDK 0.1/1.0 impossible à faire cohabiter ;
  rejetée par l'utilisateur au profit de la bascule en un bloc depuis `web/v2/` (X31).
- **SharedWorker pour le flux unique** : un seul `EventSource` sans élection, mais absent
  de certains navigateurs mobiles et plus dur à déboguer ; le verrou et le canal suffisent.
- **Édition en place qui applique directement** : plus rapide pour une valeur, mais motif
  obligatoire à chaque cellule (REQ-007-25) et contournement du brouillon (Q-021-1).
- **Bandeau seul, sans pastille** (007) : remplacé par le brief (barre d'état).

## Risques

- **Reka UI** : contournements de comportements non documentés (020, REQ-020-33) ; une
  montée de version de Reka casse au plus des scripts clavier, jamais un écran en silence.
- **Contrat 022 et ETag composite** : la comparaison sur `version` suppose ce champ dans
  les corps : servi par tout objet depuis 006/H21 ; à défaut, relecture conditionnelle
  (304), plus coûteuse mais correcte.
- **Poids** : framework et `@kartenn/ui` comptés dans les 300 Ko ; mesuré dès la phase 2.
- **Raccourcis et technologies d'assistance** : revue `a11y-auditor` avec un lecteur
  d'écran en mode navigation, pas seulement axe.

## Stratégie de test

| Niveau | Quoi |
|---|---|
| Vitest (SDK) | clés et normalisation, fraîcheur par famille, 304, optimisme et retour, 202, 412, index des dépendants, flux (événements simulés : `ready`, `changes`, `truncated`, `reset`, doublons), élection du flux entre onglets (simulée) |
| Vitest (shell) | registre des raccourcis (conflits, portée, désactivation), modèle des filtres tiré du contrat, `label`, éditabilité d'une cellule |
| Playwright parcours (`web/v2/e2e`) | déplacements : cibles refusées, refus du serveur après acceptation du client, attente sans optimisme ; test de propriété de l'arbre (graine fixée, rejouable) ; parcours de l'ancien shell portés (liste de parité) ; fraîcheur à deux navigateurs ; édition en place (brouillon, appliquer, 202, 412) ; raccourcis ; palette ; lecture au passé ; plugins |
| Playwright captures | écrans clés comparés aux maquettes validées (020) |
| axe, clavier | chaque étape ; scripts APG des composants (020) |
| `bench-web` | REQ-021-30 |

## ADR

[0037](../../docs/adr/0037-couche-de-donnees-du-client.md) (couche de données),
[0038](../../docs/adr/0038-partage-des-composants-avec-les-plugins.md) (partage avec les
plugins, amende 0025), acceptées le 2026-10-23 ; ADR 0011 et D17 inchangées.

## Références

- Spec 022, design § « Contrat consommé par les clients » ; 006/H19 (ETag composite).
- WHATWG HTML § 9.2 (`EventSource`), § 8.1.5 (import maps, `integrity`).
- Web Locks API : https://w3c.github.io/web-locks/ ; Broadcast Channel : WHATWG HTML
  § 9.5.
- Event Timing et INP : https://w3c.github.io/event-timing/ ; https://web.dev/articles/inp.
- Layout Instability (CLS) : https://wicg.github.io/layout-instability/ ;
  https://web.dev/articles/cls.
- bfcache : https://web.dev/articles/bfcache.
- TanStack Query, valeurs par défaut et mises à jour optimistes :
  https://tanstack.com/query/latest/docs/framework/vue/guides/important-defaults ;
  `…/guides/optimistic-updates`.
- WCAG 2.2, 2.1.4 « Character Key Shortcuts » : https://www.w3.org/TR/WCAG22/#character-key-shortcuts.
- Activation de l'utilisateur (tâche 24f) : WHATWG HTML, « Tracking user
  activation » et interface `UserActivation`,
  https://html.spec.whatwg.org/multipage/interaction.html ; WCAG 2.2, 2.5.7 « Dragging
  Movements » : https://www.w3.org/TR/WCAG22/#dragging-movements.
