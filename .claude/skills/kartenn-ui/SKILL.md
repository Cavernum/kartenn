---
name: kartenn-ui
description: Contrat d'écriture de l'interface de kartenn (nouveau shell web/v2, bibliothèque @kartenn/ui, plugins de première partie) — jetons, couches CSS, composants et leurs motifs APG, états des vues, CSP, raccourcis réservés, pièges de Reka UI, clichés à éviter. À suivre pour toute écriture ou relecture sous web/.
paths:
  - "web/**"
---

# kartenn-ui — écrire l'interface de kartenn

Sources : spec 020 (`specs/020-systeme-de-design/`, design § « Brief », « Jetons »,
« Architecture CSS », « Inventaire des composants »), spec 021 (shell v2, § « Raccourcis »),
ADR 0036 à 0039, `docs/reference/systeme-de-design.md`. Ce skill les résume ; en cas
d'écart, la spec fait foi. Le code nouveau vit sous `web/v2/` (espace pnpm distinct,
non servi avant la bascule) ; `web/` ne reçoit que des correctifs.

## 1. Contrat

1. **Seulement `@kartenn/ui` et les jetons.** Un écran ou un plugin n'écrit ni bouton, ni
   champ, ni liste de choix, ni table brute (lint), n'importe pas `reka-ui` (lint), et ne
   pose aucune valeur brute : couleur, longueur, rayon, ombre, durée, police viennent d'un
   `var(--k-…)` (Stylelint). La seule source des valeurs est
   `web/v2/ui/src/tokens/tokens.css`.
2. **Tout composant nouveau remonte à l'agent principal.** Jamais de composant local à un
   écran qui double un composant de la bibliothèque ; la bibliothèque s'écrit par un seul
   agent à la fois (ADR 0039, § 6), un composant (ou une petite famille) par tâche, avec
   sa page de catalogue, ses captures et son script APG.
3. **Toute vue de données a trois états** : chargement en squelette de taille fixe ; vide
   avec une phrase et une action ; erreur avec le code copiable (`CodeBadge`) et
   l'identifiant de requête (`Request-Id`). Jamais de vue blanche. Dans le shell, un
   problème de l'API passe par `web/v2/shell/src/problems/` et lui seul (REQ-021-20) :
   `ProblemState` pour l'état d'erreur d'une vue, `NextPageAlert` pour une page suivante
   refusée (lignes gardées), `useProblems().lines()` pour un `InlineAlert`, `sentence()`
   pour une cellule ou un champ, `toastCodes()` pour un `Toast` ; `NetworkError` du SDK
   (pas de réponse) n'est pas un bogue du client ; la phrase traduit le `type` (espace
   `problem` du dictionnaire, puis `labels.problem.<slug>`), le code montré est le `type`
   tel que servi.
4. **Lectures et mutations par le SDK** (clés de cache, préchargement, écritures, ADR
   0037) ; aucun `fetch` dans un écran.
5. **Couleur = sens, jamais seule** : un état a sa couleur, son icône **et** son libellé
   (`StatusBadge`) ; un environnement a sa pastille **et** son libellé (`EnvChip`) ; un
   différentiel a son signe (`+`, `−`, `~`) et son libellé.
6. **Clé et libellé** (REQ-020-21) : afficher le libellé dans la langue, la clé en
   infobulle et copiable ; libellé absent → la clé en chasse fixe, jamais une chaîne vide.
7. **Chasse fixe et chiffres tabulaires** pour adresses, préfixes, VID, MAC, codes,
   identifiants, compteurs et dates.

## 2. CSS

- Couches, dans cet ordre, déclarées une fois par `styles/layers.css` :
  `@layer reset, tokens, base, components, plugins, utilities`. Toute règle est dans une
  couche (règle `kartenn/known-layer`). Composants : `@layer components` ; plugins de
  première partie : `@layer plugins`, préfixe `k-<plugin>-`.
- Classes `k-<composant>` et `k-<composant>__<partie>` ; état en attribut ARIA ou
  `data-state` (pas de classe d'état) ; variante `data-variant` ; taille `data-size`.
- Propriétés logiques (`margin-inline-start`, `inline-size`), jamais physiques.
- Pas d'`!important`, pas d'identifiant, trois sélecteurs composés au plus.
- Plans : couches flottantes (menu, popover, liste, calendrier) et couches modales
  (dialogue, tiroir, feuille) sur `--k-z-modal`, la plus récente au-dessus (un menu dans
  un dialogue est sur lui) ; toasts sous elles (`--k-z-overlay`) ; infobulles au-dessus de
  tout (`--k-z-toast`).
- Ombres : `--k-shadow-overlay` et `--k-shadow-modal` dans les seules feuilles des
  composants flottants (liste `FLOATING` de `web/v2/stylelint.config.js`) ; ailleurs, un
  liseré intérieur `--k-shadow-inset-…` seulement.
- Une propriété personnalisée locale s'appelle `--k-<composant>-…` et vaut un jeton.
- Mouvement (020 § « Mouvement », politique et réalisation) : durées `--k-duration-*`,
  courbes `--k-ease-*`, amplitudes `--k-motion-*`, rotations `--k-turn-*` seulement ; sous
  mouvement réduit (préférence du système ou `data-motion="reduce"`), durées nulles sauf
  `fade`/`slow` et amplitudes nulles. `transform` (`translate`, `scale`, `rotate`),
  `opacity` et couleurs seulement ; opacité d'une couche en
  `max(var(--k-duration-medium), var(--k-duration-fade))`. Couche de Reka : entrée par
  `@starting-style`, sortie par `k-fade-out` (la `Presence` attend un `animationend`) ;
  focus placé sans attendre ; pas de `mode="out-in"`, pas de View Transitions, pas de
  minuterie. Jamais animés : tri, filtre, actualisation, valeurs, défilement, contenu d'un
  nœud, changement de page. Chevron de repli : `k-chevron` + `data-open`. Aucune animation
  en boucle hors indicateur de chargement ; le reflet du squelette (classe partagée
  `k-skeleton-fill`, jamais recopiée) tourne tant que la zone charge, arrêté par le
  mouvement réduit (système ou `data-motion="reduce"`, le mécanisme de WCAG 2.2.2).

### Structure avant style (spec 020 § « Structure avant style », 024/M12, M15)

La géométrie se règle avant la couleur : une maquette qui déborde ou se décale à une
largeur est fausse, même belle à 1280 px.
- **Pistes élastiques** : `minmax(0, 1fr)`, jamais `1fr` nu ; tout enfant de grille ou de
  flex qui porte un contenu long a `min-inline-size: 0`.
- **Contenu long** : il défile dans son emplacement (`overflow: auto`), jamais la page ;
  aucune page ne défile horizontalement de 1024 à 1920 px.
- **Tables** : en-tête et lignes dans une seule grille (`grid-template-columns` sur la
  grille, lignes en `subgrid`), en-tête collant dans le même conteneur de défilement ;
  jamais deux grilles qui « devraient » avoir les mêmes colonnes.
- **Surimpressions** : menus, sélecteurs, infobulles dans la couche `layers` du cadre
  (`providePortalTarget`) ; la surface en `isolation: isolate`, pour qu'un en-tête collant
  ne passe pas au-dessus du panneau droit ni d'un menu.
- **Barres d'outils** : `Toolbar` replie dans « … », jamais de retour à la ligne.
- **Messages** : une phrase va à la ligne, jamais d'ellipse sans moyen de lire le texte
  entier ; une liste longue dans un lieu étroit est une `ExpandableGrid`.
- **Cinq largeurs** : avant de rendre une maquette ou un écran, le voir à 1440, 1280,
  1024, 768 et 390 px, en clair et en sombre ; la capture le prouve ; rien ne défile de
  côté à 320 px hors d'une grille (`layout.spec`).
- **Adaptation** (spec 020 § « Adaptation à la largeur ») : le cadre seul lit la fenêtre
  (`@media` en syntaxe d'intervalle, seuils de `WIDTH_CLASSES` recopiés, `data-width`) ;
  un composant lit sa racine conteneur (`container-type: inline-size`, `@container` aux
  seuils de `CONTAINER_WIDTHS` seulement), jamais une `@media` de largeur ; `pointer` et
  `hover` en `@media` restent permis. Grilles : `priority` sur les colonnes secondaires
  (2 sous `md`, 3 sous `lg`), sélecteur « Colonnes » fourni par la grille ; tuiles en
  `Grid columns="auto"` ; rien de réservé au survol.
- **Droits** : une action interdite reste visible, `aria-disabled`, infobulle « Il faut
  `<permission>` » ; jamais d'encart permanent des droits.

## 3. CSP (ADR 0025, REQ-020-14)

- Aucun attribut `style` en chaîne (`style="…"`, `:style="'…'"`, gabarit), aucun `<style>`
  injecté, aucun `cssText`, aucun `setAttribute('style', …)`, aucun `v-html`.
- Valeur dynamique (position d'une couche, largeur de colonne, décalage d'une ligne
  virtualisée) : `el.style.setProperty('--k-…', v)` ou `:style` **en objet** dont les clés
  sont des jetons `--k-…` (CSSOM, permis par `style-src 'self'`).
- Reka UI : `ComboboxViewport`, `SelectViewport` et `Splitter*` injectent un `<style>` :
  interdits (lint).
  Tout autre composant pris en défaut par le parcours CSP rejoint la liste.

## 4. Inventaire (motif APG — à compléter au fil de P4)

Statut : ☐ à écrire, ◐ version visuelle, ● complet (états, clavier, captures).

| Composant | Motif APG ou rôle | Statut |
|---|---|---|
| `Icon` | `aria-hidden` par défaut ; nom obligatoire si seule porteuse de sens (`meaningful` + `label`, vérifié au typage) | ◐ |
| `Stack`, `Cluster`, `Grid`, `Split` | mise en page ; écart par `gap` (échelle), `Split` dans l'ordre de lecture | ◐ |
| `Heading` | titre `h1` à `h6` : `level` (le plan) et `size` (`page`, `section` ; défaut `page` au niveau 1) séparés ; attributs au titre (`id`, `tabindex="-1"`) ; jamais une classe `k-…__title` recopiée ni un titre nu dans un plugin Vue sans feuille (021/A23, A27) | ● |
| `AttributeList` | `dl` en une grille, paires en `subgrid` ; `columns` ; `tile` : blocs côte à côte dans une `Grid`, lignes partagées ; valeur par l'emplacement nommé d'après sa clé ; absente ou emplacement vide : `NoValue` ; `mono` ; jamais un `dl` brut en `Grid` dans un plugin | ● |
| `NoValue` | valeur absente : tiret montré (`aria-hidden`), « non renseigné » lu ; `label` : les mots de la vue (« Aucun VLAN ») ; rendue par `AttributeList`, et par `DataGrid` et `TreeGrid` pour une cellule `null` (`undefined`, `""` : vide) ; dans un emplacement de cellule, la vue la pose ; jamais un tiret recopié (tâche 020-30) | ● |
| `Panel` | `section`, titre `h2` ; région nommée pour le panneau principal seul (`main`) ; `detail` à côté du titre, hors de lui (`mono`) ; emplacements `actions` (une `Toolbar` y replie), `toolbar`, corps, `footer`, sans enveloppe s'ils manquent ; `flush` (grille ou arbre sans bordure propre) ; `list` : `data-list` sur la section et le corps, rangées nommées, la `DataGrid` virtualisée enfant direct du corps part de `--k-size-list-max` et prend la hauteur donnée au panneau, sans plafond, un en-tête et six lignes au moins (seul, dans un onglet ou un tiroir : la hauteur d'une liste) ; un hôte qui remplit est une grille d'une rangée `minmax(auto, 1fr)` dont le panneau est l'enfant, quand `[data-list]` tient une grille virtualisée, et pose `--k-panel-list-basis: var(--k-space-0)` (la surface du cadre du shell ; à la page d'un plugin, l'hôte de l'élément et l'élément aussi, quand le panneau est enfant de l'élément, sans enveloppe du plugin : 021-22f-i3) ; jamais un panneau recopié dans un plugin (021-22f-i1) | ● |
| `Button`, `IconButton` | Button ; occupé = `aria-disabled` + `aria-busy` (reste focalisable), bascule `aria-pressed`, raccourci `aria-keyshortcuts` ; `disabled` natif sort de l'ordre de tabulation : une action refusée avec motif prend `forbidden` ou `reason`, jamais `disabled` ; occupé ou refusé, un `submit` n'envoie rien ; `IconButton` : infobulle automatique de son nom et de son raccourci (`shortcut`), décorative, montée ouverte seulement ; refusé, son nom puis le motif, la description = le motif seul ; cibles ≥ 24 px (`sm` en compacte) | ● |
| `TextField`, `FormField` | champ natif étiqueté ; `FormField` : étiquette, erreur puis aide par `aria-describedby`, l'erreur dite dans une région `polite` présente vide avant elle ; l'emplacement reçoit `id`, `labelId`, `describedBy`, `invalid` ; `group` : groupe nommé et décrit (cases, bascules) ; `TextField` (sur `FormField`) : `aria-invalid`, en attente dit en mots (`aria-busy`), lecture seule, chasse fixe | ● |
| `Select`, `Combobox` | Select-Only Combobox (Reka : options focalisées ; Entrée, Espace, Bas, Haut ouvrent sur la choisie ; Échap sans choisir ; Tab choisit, ferme et passe au contrôle suivant ; `readonly` ne s'ouvre pas ; `inlineLabel` dans une barre) ; Combobox (`aria-autocomplete="list"`, sélection manuelle, `aria-activedescendant`, `aria-selected` sur la mise en avant, coche sur la valeur prise ; `suggest(texte, signal)` après 150 ms, annulée par un texte plus récent ; Alt+Bas ouvre sans bouger, Bas va à la première, Entrée prend la mise en avant sinon `submit`, Échap ferme et laisse le suivant à la couche, Origine/Fin dans le texte ; nombre, chargement, rien, échec dits par une région `polite` présente avant) ; liste commune `Select/options.css`, au moins aussi large que le champ | ● |
| `FilterChip`, `FilterPicker` | Button + Combobox en séquence dans un popover non modal (Reka) : la barre (`role="group"` nommé) tient les pastilles et « Ajouter un filtre » (`aria-haspopup="dialog"`, `aria-expanded` sur le déclencheur, pastille ou bouton ; le même une seconde fois ferme, un autre reprend le popover) ; dans le popover, défilant dans la fenêtre (1.4.10), « Annuler » puis « Appliquer » ; propriété dans sa liste fermée ouverte à l'ouverture (libellé puis clé ; clé seule en chasse fixe), puis l'opérateur (si plusieurs) ou la valeur ; valeur par liste fermée (`options` ou `suggest`, plusieurs pour `eq`) ou champ typé (`number`, `prefix`, `address`, `date` ; `within` prend un préfixe) refusé avant l'application, motif lié au champ ; deux Échap ; laissé à moitié, un filtre reste brouillon (hors URL), « Annuler » l'écarte ; focus rendu à la pastille appliquée ou au bouton ; appliqué et retiré dits par une région `polite` ; URL = paramètres de la route (`filtersToParams`, `filtersFromParams`, `checkFilter` ; valeur hors type relue et marquée invalide) ; filtre de colonne (A7) : l'hôte ouvre la barre sur la propriété d'une colonne (`openFor(clé, origine)`, son filtre appliqué à modifier, sinon un nouveau, focus à la valeur) depuis l'événement `filter` du `DataGrid` (Alt+Bas, entonnoir), le focus rendu à l'en-tête ; `openAdd()` pour `/` ; `focusAdd()`, le focus sur « Ajouter un filtre » quand l'hôte retire les filtres (jamais `$el` : racine sans rendu, un nœud texte) | ● |
| `DateTimeField`, `PeriodPicker` | segments ISO 8601 (`AAAA-MM-JJ hh:mm`, `dir="ltr"`), chacun un Spinbutton (chiffres qui avancent, séparateurs, Haut/Bas qui bouclent, Origine/Fin, Gauche/Droite, Retour arrière ; Tab de segment en segment) dans un groupe nommé (`FormField` `group`) ; chaque segment décrit comme le groupe (refus puis aide : la raison d'un champ en lecture seule) ; fuseau IANA et décalage écrits, décrivant l'heure ; valeur `AAAA-MM-JJ` ou instant RFC 3339 en UTC, `null` si vide, incomplète ou impossible ; impossible (31 février, 25 h, heure sautée) gardée, refusée au départ du champ ou par `check()`, motif lié et dit ; Date Picker Dialog : popover modal de Reka nommé par son bouton (Alt+Bas aussi), grille du mois nommée par son titre `aria-live`, flèches, Origine/Fin, Pg préc./suiv. (Maj : année), Entrée/Espace, Échap ; `PeriodPicker` : formulaire `valid_at`/`as_of`, raccourcis dits, refus à l'envoi (impossible, `as_of` futur) avec focus sur le champ, refus de l'hôte par `errors` et ses codes copiables par `problem`, « Revenir au présent » hors présent ; la couche autour est à l'hôte ; pas de bibliothèque de dates (`Intl`) | ● |
| `Checkbox`, `Switch` | Checkbox (deux et trois états : modèle `true`, `false` ou `"mixed"` posé sur `indeterminate`, jamais `aria-checked` sur la case native ; mixte, elle se coche au basculement) ; Switch (`button` `role="switch"`, `aria-checked`, Espace et Entrée ; réglage pris aussitôt seulement, sinon `Checkbox`) ; étiquette englobante : la rangée est la cible (≥ 24 px, étiquette cachée comprise), l'aide hors du nom (`aria-describedby`) | ● |
| `Tabs` | Tabs (activation manuelle : flèches en boucle, Origine, Fin déplacent le focus ; Entrée, Espace activent ; un arrêt de tabulation, puis le panneau) ; `keepMounted` (panneaux) : un panneau montré une fois reste monté, caché, pour qu'une saisie survive au changement d'onglet ; trop d'onglets pour la largeur, la liste va à la ligne, jamais ne défile de côté, un onglet jamais plus large qu'elle (son libellé va à la ligne ; 1.4.10) | ● |
| `Menu` (bouton et menu) | Menu Button, Menu (un composant) ; Entrée, Espace, Bas ouvrent sur la première entrée, Haut sur la dernière ; flèches en boucle, Origine, Fin, saisie ; Échap rend le focus au bouton ; Tab, Maj+Tab ferment et passent au contrôle d'après ou d'avant le bouton ; raccourci par `ShortcutHint` (combinaison aussi en `aria-keyshortcuts`, séquence en description) ; entrée refusée (`disabled`, ou `reason`, `forbidden` seul) focalisable (`aria-disabled`), motif en description et infobulle ; entrée à cocher (`menuitemcheckbox`, menu gardé ouvert) ; entrées `radio` (`menuitemradio` en groupe, l'une cochée) | ● |
| `Dialog`, `AlertDialog`, `Drawer` | Dialog (Modal), Alert Dialog ; `Drawer` modal seulement ; `aria-modal` écrit, reste caché ; déclencheur dans `trigger` (`aria-haspopup="dialog"`, `aria-expanded`) ou bouton de l'hôte sur le modèle ; focus : `data-autofocus`, sinon premier champ du corps, sinon premier contrôle ; `AlertDialog` toujours sur « Annuler » (ignore `data-autofocus`) ; Tab en boucle ; Échap ; focus rendu à l'ouvreur, au bouton du menu si c'était une entrée (`internal/modal.ts`) ; `AlertDialog` : `cancel` (Échap, « Annuler » seulement, pas une fermeture par le modèle), `confirm`, pas de clic dehors | ● |
| `SidePanel` | `complementary` non modal + Tabs ; surimpression de la surface à toute largeur, jamais à côté (hôte positionné, surface `isolation: isolate` ; la surface garde sa largeur et ses colonnes), redimensionnable (Window Splitter maison) ; `cover` en classe étroite (toute la surface, sans poignée) ; `sheet` en classe compacte (toute la fenêtre, « Retour ») ; `rail` : replié, languette dans le flux (piste `auto` de l'hôte) dont le chevron « Ouvrir le panneau » le rouvre ; entre et sort depuis son bord (`<Transition>`, jamais au premier rendu) ; ce qu'il couvre est `inert` (`cover` : son conteneur ; `sheet` : Dialog (Modal), tout jusqu'à `[data-k-modal-scope]`) ; par-dessus la fin, publie `--k-side-panel-inset` (marge de défilement de l'hôte) ; Échap le ferme, depuis un combobox fermé aussi ; une popup ouverte et une composition le gardent (`ownsEscape`, partagé avec `BottomPanel`) ; Échap revient au panneau depuis un champ aussi ; un panneau qui tient des champs reçoit `modified` (booléen) de son hôte (Q-021-22 et son complément, 021-12qa) : modifié, Échap, la croix, « Retour » ou `close()` exposé (le `]` et le compteur de l'hôte passent par lui, jamais par le modèle) demandent « Abandonner les modifications ? » (`PanelLeave` : Continuer la saisie rend le focus au champ ou au bouton, Abandonner ferme, émet `close`, l'hôte jette la saisie), intact il se ferme tout de suite ; `ask()` exposé pose la question sans fermer (garde de route de l'hôte) ; `modified` repassé à faux retire la question ; le modèle mis à faux ferme sans demander ; un contrôle qui prend Échap pour lui l'arrête (`preventDefault`) ; `shortcut` (`]` du shell) sur la croix et la languette | ● |
| `CommitForm`, `SplitButton` | champs étiquetés, Ctrl+Entrée ; `readonly` ou `reason` seul : champs `readonly` dans l'ordre de tabulation, motif dit ; Button + Menu Button (un `reason` seul refuse l'action, au menu comme au bouton ; `disabled` sans motif : bouton désactivé, hors de l'ordre de tabulation) | ● |
| `Toolbar` | Toolbar ; actions repliées dans « … » par priorité, qui gardent leur refus et leur motif ; sous 360 px, l'action principale seule ; entrées `more` toujours dans « … » (un seul « … » par barre) | ● |
| `MatrixGrid` | Grid ; en-têtes de lignes et de colonnes figés ; croix de survol ou de la cellule active (`data-cross`, en-têtes compris) ; `axes` : sens lignes ↓ colonnes → au coin et pointes d'accent sur les bordures de la croix (`data-flow` : fin de l'en-tête source, bas de l'en-tête destination, début et haut de la cellule montrée ; pseudo-éléments, retournées en RTL) (virtualisation au-delà de 50 × 50 à venir) | ● |
| `Toast` | `status` / `alert`, pause au survol et au focus ; maison : `createToasts` + `provideToasts`, une `ToastRegion` au cadre (`show`, `dismiss`) ; en bas au milieu, sous une couche modale (qui dit ses issues en elle, jamais par un toast) ; deux régions vivantes présentes vides, `aria-atomic="false"` ; erreur, avertissement, toast à action sans durée, les autres 8 s ; aucun toast ne prend le focus ; Tab les atteint (repère « Notifications ») ; survol, focus, page cachée, couche modale par-dessus les retiennent (2.2.1) ; Échap ou la croix ferment ; au clavier, focus au toast voisin sinon d'où il venait sinon au contenu principal, d'un clic à personne | ● |
| `Tooltip`, `Popover` | Tooltip (`useTooltip`, action refusée : `forbidden`, `reason` sur `Button`, `IconButton`, entrée de `Menu`) : focus clavier (`:focus-visible`) aussitôt, survol après 300 ms, survolable, fermé au départ du focus ou du pointeur (le pointeur qui part laisse ouverte celle du focus clavier), ou d'un défilement qui déplace l'ancre ; ouverte par `listeners(enabled, { pin, passEscape })`, Échap la ferme où que soit le focus (1.4.13) : sous le pointeur seul, rien d'autre ne reçoit la touche ; sous le focus, la couche autour reste (défaut empêché), sauf `passEscape` (infobulle du nom d'un `IconButton`) : la touche va ensuite au contrôle (son dialogue, sa grille) ; jamais sur un bouton dont le menu est ouvert (`aria-expanded`) ; un clic l'épingle si `pin`, sinon la ferme ; `placeAt` : ce contre quoi la bulle se place dans une ancre large (le libellé de la cellule du nœud d'un `TreeGrid`), l'ancre gardant focus, survol et appui ; `Popover` : Dialog non modal (déclencheur `trigger`, nommé par son titre (un titre `h2`), sans description (corps structuré), focus sur lui ; déclencheur ouvert marqué ; Échap ou la croix rendent le focus ; Maj+Tab au début revient au déclencheur, Tab après la fin passe à ce qui le suit, sans sortir d'un dialogue modal ; borné à la fenêtre, corps qui défile = arrêt de tabulation) ; surface `k-popover` partagée (menu, `FilterPicker`) | ● |
| `Breadcrumb`, `SidebarNav` | Breadcrumb (`aria-current="page"` ; lien coupé : libellé entier en infobulle) ; Disclosure dans `navigation` (espace vide omis ; repliée : espaces ouverts, listes nommées par leur espace, noms gardés, compteur dit avec son unité par `badgeLabel` et jamais nombre nu, infobulle décorative après chaque contrôle au survol et au focus clavier ; « Rechercher » émet `palette` ; `singleKeys` faux : `[` ni montré ni déclaré) | ● |
| `CommandPalette` | Combobox dans un Dialog modal (liste `position="inline"`, sans Viewport) ; `aria-modal`, `useOpener` ; sélection automatique (première entrée mise en avant et `aria-selected`, Entrée la lance), l'hôte filtre ; Échap ferme, Tab reste dans le champ ; nombre dit par une région `polite` (« Chargement » tant que `loading`) ; raccourci comme dans `Menu` | ● |
| `DataGrid` | Grid (maison) ; une seule grille, lignes en `subgrid` (024) ; tri (`aria-sort`) et filtre de colonne (Alt+Bas, `filter`) ; flèches, Origine, Fin, Ctrl+Origine/Fin, Pg préc./suiv. (un écran) ; colonne de message `wrap` (va à la ligne) ; états de ligne `draft`, `review`, `removed` (barrée), ligne entrée dans un brouillon éclairée une fois (`data-fresh`) ; racine conteneur, colonnes à `priority` masquées par `@container` et sélecteur « Colonnes » (`columnVisibility`), clé collante ; sélection Espace, Maj+Espace, Maj+Haut/Bas, Ctrl+A (`selectable` : colonne de cases ; `"single"` : clic) ; widgets d'une cellule hors tabulation (Entrée, F2, Échap) ; colonne jamais plus étroite que son en-tête ; virtualisée au-delà de 200 lignes, et dès la première tant que `rowCount` vaut `-1` (une page suivante annoncée : l'hôte d'une liste paginée le passe jusqu'à la dernière page, 021-22f-f ; lue entière, la même liste reste virtualisée, `sameList`, jusqu'à une autre lecture, un filtre, un tri ; Ctrl+F ne voit que les lignes montées ; le défileur de la grille à `tabindex="-1"`, jamais un arrêt de plus dans Firefox, et focalisé il rend le focus à la cellule du point d'arrêt ; haute de `--k-size-list-max` au plus, sauf dans le panneau d'un écran de liste, `Panel` `list` : la grille virtualisée y prend le reste de la fenêtre, seul défileur de l'écran, un en-tête et six lignes au moins, la surface défilant en dessous ; non virtualisée, sa hauteur propre, 021-22f-h) (ligne du focus et de l'éditeur gardées montées ; événement `window`, `end` parmi les lignes chargées = `ListWindow.end` ; `rowCount` pour `aria-rowcount` ; liste paginée au-delà de dix pages : la première lâchée, les lignes en vue gardées à leur place, `rowOffset` ; lignes mesurées après le rendu, jamais dans leur `ref`, état `paged`) ; chaque ligne du corps est un composant interne (`DataGridRow`, contexte `row.ts`) rendu à nouveau seulement quand sa ligne, sa clé, son index ou ce qu'elle lit changent : l'état partagé de la grille (point d'arrêt, éditeur, erreur ouverte, sélection) lu par la clé de la ligne, un pas de flèche ou l'appui sur un lien rend deux lignes ; chaque état de l'hôte demandé une fois par cellule et gardé pour l'objet de la ligne (`factsOf`, comme `TreeGrid`) : la ligne, la table des raisons cachées, l'infobulle et l'éditeur lisent le même, un état réactif de l'hôte changé pour une cellule ne redemande que sa ligne (les fonctions de l'hôte lisent de l'état réactif, comme un `computed` ; `data-fresh` lit `rowState` à part, 021-22f-c) ; les emplacements de l'hôte transmis à la ligne (un hôte compilé la laisse, une fonction de rendu la rend avec la grille) ; aucun commentaire entre `v-if` et `v-else` d'un gabarit de lignes (en développement, chaque ligne patchée en entier) ; les widgets des cellules sortent de la tabulation au montage, puis par l'observateur des mutations de la grille, avec ou sans colonne d'extension (un lien qu'un composant de l'hôte montre seul, après une lecture), jamais par un balayage à chaque rendu (021-22o-b) ; édition : `editable`, `validate`, `commit`, `v-model:editing`, emplacement `editor` (Entrée ou F2, Échap, Entrée ou Tab ; Ctrl+Entrée : `commit` marqué `now`, « appliquer maintenant », à l'hôte d'en décider ; `options` : liste fermée d'une cellule (clé tenue, libellé montré, lue à l'ouverture), son éditeur une liste ouverte avec lui (`internal/CellSelect.vue`) : Entrée, un clic ou Tab choisissent et valident, Échap ferme la liste puis annule, la liste au calque n'est pas une sortie de l'éditeur (`aria-controls`) ; `readonlyReason` : pourquoi une cellule n'a pas d'éditeur, sa description et son infobulle (survol après le délai, focus clavier aussitôt, appui jusqu'à un appui ailleurs, clic aussitôt ; survolable, le pointeur passant sur les cellules d'en dessous ; Échap la ferme sans autre effet, même sous le focus de la cellule (pas de `passEscape`) ; jamais sur l'éditeur ouvert ni à côté d'une bulle d'erreur) ; `stateReason` : pourquoi une cellule est dans son état, le motif d'une écriture retenue en revue, de même ; `rowReason` : pourquoi une ligne est dans son état (`rowState`), dit par sa première cellule, celle du mot caché, de même), erreur dans la bulle (jamais dans la cellule), dite par l'`alert` de la grille ; `resizable` : poignée `separator` (F2 depuis l'en-tête, flèches, Origine, Fin ; glisser ; clic = largeur de jeton suivante), `columnWidths` ; colonne d'extension (`element`, propriétés `row` et `elementProps` ; `undefined` : aucun élément sur la ligne, comme `TreeGrid` ; emplacement `extension` : l'hôte y pose son contenu, `ExtensionSlotProps` ; le shell y met `ExtensionElement` `cell`, l'erreur du plugin dite courte dans sa cellule avec son code, 021-11o2) | ● |
| `ExpandableGrid` | `DataGrid` compacte (compte de lignes, `visibleRows`, `compactColumns`) + `IconButton` « Agrandir » qui ouvre la même table dans un `Dialog` `lg` `contained` (focus piégé, Échap, focus rendu au bouton) ; tri et filtres de l'hôte, partagés ; édition et raisons comme la `DataGrid`, dans les deux grilles (`editable`, `validate`, `commit`, `readonlyReason`, `stateReason`, `rowReason`) | ● |
| `TreeGrid`, `Tree` | Treegrid (maison) ; Tree View (`TreeRoot`/`TreeItem` de Reka, touches interceptées avant Reka en capture : Haut, Bas, Origine, Fin, Droite, Gauche, `*`, Entrée/F2 renomment, recherche à la saisie des seuls caractères imprimables ; `data-k-typeahead` ; sélection par identifiant, nœuds `markRaw` ; nom court, détail en description) ; garde d'affichage (`guarded`, `misplaced`) ; virtualisés au-delà de 200 lignes par `useVirtualRows` (pas le `TreeVirtualizer` de Reka), ligne du focus gardée ; dans `TreeGrid`, aucun survol pendant un défilement (`data-scrolling` sur la grille, corps sans `pointer-events` du premier `scroll` à 150 ms après le dernier, rendu dès qu'un pointeur bouge 50 ms après le dernier `scroll`, jamais bouton appuyé ni pendant un glisser, 021-22e-e) ; dans `TreeGrid` encore, chaque ligne de nœud est un composant interne (`TreeGridRow`, contexte `row.ts`) rendu à nouveau seulement quand sa ligne, son index ou ce qu'il montre changent (le point d'arrêt et la sélection, lus par la clé de la ligne dans des `computed` : un pas de focus rend deux lignes), ce que l'hôte dit des cellules d'un nœud demandé une fois par cellule et gardé (`factsOf`, un `computed` par nœud, lu par la ligne et la table des raisons) : les rappels de l'hôte (`nodeState`, `cellState`…) restent les mêmes fonctions d'un rendu à l'autre et lisent un état réactif, et les ids des raisons (`cellReasons.ts`) sont fixes par phrase (021-22e-b, 22e-c) ; enfants paginés (`more`, ligne « Afficher la suite », `load`, `aria-setsize="-1"`) ; avis d'un niveau plafonné (`notice: true`, ligne `kind: "notice"` après ses frères, hors de `aria-setsize` et du compte dit d'une page, jamais sélectionnée, déplacée ni cible, Entrée ou un clic l'activent : `activate`) ; `parentMode` : `derived` sans aucun déplacement, `declared` : glisser vérifié par `canMove` avant mise en évidence, Ctrl+X/Ctrl+V, `openMove(id)` (« Déplacer vers… », cibles acceptées seules : l'hôte d'un arbre `declared` l'offre pour le nœud choisi, alternative au glisser pour un pointeur seul, 2.5.7), intention `move`, `moveState` ; `nodeState` : `draft`, `loading-children`, `moved` (ligne au présent d'un objet que le brouillon déplace : estompée, marque `move`, « déplacé dans le brouillon ») et `preview` (sa ligne à la place d'après : liseré tireté, marque `circle-dashed`, « aperçu du brouillon »), jamais deux lignes d'un même objet distinguées par le seul niveau (021/A27) ; `TreeGrid` : cellules APG Treegrid (Droite ouvre puis entre dans la ligne), contrat d'édition (`editable`, `validate`, `cellState`, `commit`, `editing`, `options` ; `readonlyReason`, `stateReason` : mêmes noms et même description, même infobulle que la `DataGrid`, `internal/cellReasons.ts`), « + » (`addLabel`, `add` ; refusé visible avec sa permission ou son motif, `addBlocked`) ; sur la cellule du nœud, Entrée active la ligne (sa fiche), Tab entre dans le « + » (021/A20) ; colonne d'extension comme la `DataGrid` (`element`, `row` le nœud, `elementProps` ; `undefined` : aucun élément sur la ligne ; élément clé par sa ligne, recréé sur une ligne recyclée, 021-11o ; emplacement `extension` comme la `DataGrid`, clé de même, 021-11o2) ; `expanded`, `selected`, `active` en modèles | ● |
| `CodeBadge`, `KeyLabel`, `EnvChip`, `StatusBadge` | Button (copier ; `useCopy` : API asynchrone, sinon commande `copy` du document ; issue dite par `status` et montrée dans la bulle épinglée ; refus : texte sélectionné, « copiez-le avec Ctrl+C ») ; `CodeBadge` : nom = « Copier » caché + contenu, coupé → entier dans la bulle ; `KeyLabel`, `EnvChip` : nom = ce qui est montré, description « Clé : … », clé dans la bulle, `showKey` (à côté) ou `stacked` (dessous), `plain` dans un contrôle ou une grille dont la ligne s'active ; `EnvChip` : teinte `envHue(clé)` sauf `hue`, anneau en couleurs forcées ; `StatusBadge` : libellé par défaut de l'état | ● |
| `Skeleton`, `EmptyState`, `ErrorState`, `InlineAlert` | `status` présent vide puis rempli (le squelette seul ne porte pas `aria-busy`, qui retiendrait son annonce ; la grille ou l'arbre qui charge le porte, design ligne 25) (reflet en boucle `k-skeleton-fill`, fond fixe sous mouvement réduit, bordure transparente = contour en couleurs forcées) ; grille et arbre `loading` + `loadingRows` (CLS 0) ; `ErrorState` : `alert` présente, phrase et texte du pourquoi dedans, montrés une image après, codes hors de la région ; violations (message, règle), `type`, `Request-Id` copiables ; `problem` = un `ApiProblem` tel quel ; `InlineAlert` : `alert` pour une erreur, `status` sinon, contenu caché (`data-state="waiting"`, `visibility`) puis montré une image après sa région, donc annoncé, sans décalage ; `icon` remplace l'icône du ton ; le ton dit en mots, caché, avant le titre (« Avertissement : », 1.3.1) | ● |
| `DatePill`, `DraftCounter`, `TimeBand` | Button qui ouvre `PeriodPicker` dans un Dialog non modal sous lui (nommé par son titre, focus au premier champ, sortir par Tab ou Maj+Tab le ferme ; fermé quand la période lue change, ouvert sur un refus de l'API rendu par `errors`, ses codes par `problem`) ; bascule du panneau (`aria-expanded`, `aria-controls` ; ouvert, icône en croix) et Menu Button des brouillons ; `status` (`valid_at` : brouillon daté possible ; `as_of` : lecture seule) | ● |
| `Kbd`, `ShortcutHint` | — ; `Kbd` : une combinaison, `kbd` imbriqués, noms de touches dans la langue (Maj, Origine, Suppr) ; `ShortcutHint` : une combinaison ou une séquence (`[["g"], ["p"]]`, « g puis p »), jamais une séquence dans un seul `Kbd` ; `aria-keyshortcuts` pour une combinaison seulement (`shortcutAria`) | ● |
| `DiffList` | liste groupée, Disclosure ; signe, mot caché, `del`/`ins` ; au-delà de 200 lignes, virtualisée (`@tanstack/vue-virtual`) : défile en place, intervalles mesurés, `aria-setsize`/`aria-posinset`, tous les en-têtes gardés | ● |
| `DiffValue` | `ins`/`del` en ligne : signe attaché à sa valeur, mot caché ; `changed` avant → après | ◐ |
| `BarChart` | `role="img"` nommé par un résumé + table cachée ; SVG maison mesuré (`ResizeObserver`), infobulle décorative au survol ; l'image prend le focus, flèches de barre en barre (région `polite`) | ● |
| `BarList` | table (en-têtes de ligne, valeurs écrites), barres décoratives ; échelle `max` ou la plus grande valeur | ● |

Écrans de référence : les maquettes validées du catalogue (`/_ui/ecrans/E0` à `E10`,
design § « Maquettes », reprises par la 024) ; un écran de la 021 se compare à sa maquette, jamais à
l'ancien shell.

## 5. Raccourcis réservés (spec 021, § « Raccourcis »)

Ctrl+K (palette, partout) ; `/` (filtre de la vue) ; `?` (aide) ; `g` + lettre
(navigation : `d p r a e s c i b x h o v`, `v` étant au cœur depuis la 026, et `m t q f`
laissées aux manifestes des plugins) ; `c` (créer) ; `e`
(modifier) ; Ctrl+Entrée (appliquer ; action du bouton scindé) ; Échap (fermer,
annuler) ; `[` (barre latérale) ; `]` (panneau droit) ;
Alt+Flèche bas sur un en-tête de grille (filtre de colonne, convention maison, dite dans
l'aide). Un composant qui consomme les caractères (recherche à la saisie de l'arbre)
porte `data-k-typeahead` ; les rôles `menu`, `menubar`, `listbox`, `tree` et tout dialogue
arrêtent aussi les touches seules, comme Ctrl, Alt (AltGr compris) et Méta ; une lettre
tapée avec Verr. Maj compte comme sans. Les raccourcis à une touche se désactivent (WCAG
2.1.4). Ils sont lus au registre (`shell/src/shortcuts/`, et `shortcuts.register` du SDK
pour la vue d'un plugin) et montrés par `Kbd` (une combinaison) ou `ShortcutHint` (une
séquence) : réglage coupé, ni la palette, ni le menu du compte, ni `SidebarNav`
(`singleKeys`), ni `SidePanel` (`shortcut`) ne les montrent ; l'aide les garde, chacun
marqué « (désactivé) » dans son action, et le dit en tête. Une vue du shell donne `/`, `c`,
`e` par `useViewAction` (`filter`, `create`, `edit` ; `allowed` : le droit) ; `c` et `e`
n'agissent qu'au présent (sous `valid_at` seul aussi, marqués `dated`) et dans un cadre d'au
moins 1024 px ; refusés, ils disent pourquoi par le statut poli de la vue (`why`, `say` :
jamais une touche muette). Toute écriture passe par la porte `useWrites()` (`time/index.ts` :
période et largeur du cadre publiée par `frame/width.ts`, jamais `window.innerWidth`) et dit
son refus (`refused` : `past`, `narrow` ; `refusalWords`) au point d'action, comme le motif
`past`, sans avis permanent. Un seul rang pour toute raison de refus, bouton, cellule, touche,
commande ou dialogue : `rankedRefusal` (`time/index.ts`) — la raison durable (droit manquant,
objet livré, portée, rien où agir), puis l'état (déjà au brouillon, auteur seul, retenu par
une politique, brouillon vide ou en erreur), puis la porte (`past` avant `narrow`) ; le rang
ne change que la phrase, jamais ce qui est refusé. `allowed` et `why` d'une vue ne lisent que
les deux premiers : la palette garde la commande que la porte seule retient ; relu au moment
d'agir, le refus est celui que l'action dessine (son droit à elle). Un dialogue ou un
formulaire ouvert quand la fenêtre passe sous 1024 px reste ouvert, sa saisie gardée : sa
confirmation est refusée avec le motif (bouton `reason`, et le refus redit si elle part
quand même, par Entrée) ; élargie, elle repart. Un plugin suit la même porte : la largeur du
cadre lui vient du contexte du SDK (`context.width`, à côté de `context.time`), il lit
`writeGate(context.get())` — la règle même de `writesOf` — avant d'offrir une écriture et au
moment de l'envoyer (`useNarrow` de `plugins/machines/src/host.ts` : bouton `reason`, refus
redit à la soumission, cible d'un déplacement refusée), jamais la fenêtre ; une commande de
palette qui écrit se déclare `writes: true` (`commands.register`), la palette la garde sous
1024 px et dit le motif au lieu de la lancer (021, design « Contexte et porte d'écriture »).

## 6. Pièges de Reka UI (prototype, `docs/spikes/005-framework-web.md`)

Version exacte épinglée ; toute montée repasse les scripts clavier et le parcours CSP.
- Sélection de l'arbre : Reka stocke une **copie** ; sélection et opérations par
  **identifiant**, nœuds `markRaw`, listes en `shallowRef`.
- Arbre virtualisé : Haut/Bas visent le voisin **rendu** (appuis perdus) ; Haut et Bas
  gérés par `@kartenn/ui` sur l'index aplati.
- Pas de `*`, Entrée sélectionne, tampon de recherche pollué par les touches non
  imprimables : gestionnaire placé avant ceux de Reka (`stopImmediatePropagation`).
- `ComboboxViewport`, `SelectViewport`, `Splitter` : `<style>` injecté (CSP) ; interdits.
- Combobox ouverte : `aria-hidden` sur le reste de la page ; filtres en popover, deux Échap.
  Select ouvert : de même (modal, focus dans la liste) ; un test lit alors le bouton par
  sa classe, pas par son rôle. Select ouvert : Reka donne le focus à l'option choisie
  une fois la liste placée, et ses flèches le déplacent après ses microtâches : un script
  clavier attend l'option focalisée avant la touche suivante (sinon elle part de l'ancienne).
  Ouvert, axe y voit `aria-hidden-focus` (les contrôles laissés derrière restent
  focalisables) : faux positif, Reka tient le focus dans la liste et bloque le pointeur
  dehors ; un état ouvert se déclare `isolated` et `catalogue.spec.ts` le passe à axe
  avec cette seule exception (liste d'une cellule, `DataGrid` `choice-open`, comme `Select`).
- Combobox : Reka met en avant une suggestion de lui-même (la première à la saisie, la
  choisie à l'ouverture) ; la sélection manuelle l'efface après ses microtâches
  (`pointerleave` sur la racine, `setTimeout` 0) ; Bas et Alt+Bas, Origine et Fin passent
  par un gestionnaire en capture avant les siens ; `highlightFirstItem` (exposé, non
  documenté) met la première en avant ; Reka lie `aria-selected` à la valeur prise, par-dessus
  toute prop : il est réécrit sur les options d'après `data-highlighted`. Select : Reka garde
  Tab dans la liste (`preventDefault`) ; un gestionnaire en capture choisit, ferme et pose
  le focus sur le contrôle suivant. Le `--reka-*-trigger-width` est illisible
  (jetons seulement) : la largeur du champ est posée par CSSOM (`--k-list-anchor-width`).
- Une feuille `.css` importée depuis un composant crée un fragment vide que le build du
  shell (`kartenn-shared-modules`) ne trouve pas : une feuille partagée va dans `style.css`.
- Build du shell : `@kartenn/ui` tient en un seul fichier (groupe `ui` de
  `codeSplitting`, `vue` à part) ; sans lui, un écran paresseux scinde des composants
  dont les feuilles passent avant celle de la bibliothèque ou manquent à la page.
  `public/boot.css`, liée en premier, fixe l'ordre des couches (`test/build.test.ts`).
  Un composant du shell importé à la fois par le cadre et par une maquette du catalogue
  passe dans un morceau commun (`shell-*`) dont la feuille est refusée par ce test : il
  n'a pas de `<style>` propre (`shortcuts/ShortcutHelp.vue`).
- Popover (`FilterPicker`) : l'auto-focus d'ouverture et de fermeture d'un `FocusScope`
  est un événement qui remonte (celui d'un `Select` ou d'une liste à l'intérieur compris)
  et qui vient deux fois à la fermeture : ne traiter que celui du popover (sa cible est
  l'enveloppe qui le contient), une fois. Sans `PopoverTrigger`, le focus se rend à la
  main ; un clic sur la barre elle-même (`interactOutside` annulé) ne ferme pas.
- `PopoverContent` reçoit `aria-labelledby` = son `PopoverTrigger`, par-dessus celui qu'on
  lui pose : un popover à déclencheur est nommé par son bouton (`DateTimeField`), sauf à le
  réécrire sur le dialogue à l'ouverture (`Popover`, nommé par son titre) ; le modal ne pose
  pas `aria-modal`, à écrire. Son `FocusScope` a `loop` et entend Tab sur le dialogue avant
  nos écouteurs : un Tab qui sort se traite en capture. Non modal, un menu ou un popover
  laisse Tab aller à la fin de la page (la couche est au portail) : Tab et Maj+Tab ferment
  et passent à côté du déclencheur (`internal/tabOrder.ts` : borné au dialogue qui contient
  le déclencheur, en boucle ; sans les gardes de focus `[data-reka-focus-guard]` que Reka
  pose aux bouts de la page). Une grille dont la piste `1fr` n'a qu'une hauteur maximale
  ne rétrécit pas : un corps qui doit défiler sous un `max-block-size` est en colonne
  flexible.
- Dialog modal : Reka rend le focus à l'élément actif au montage, sans repli quand il a
  disparu (entrée d'un menu) : `internal/modal.ts` (`useOpener`). Le `Toast` de Reka n'est
  pas pris : tout Échap de la page ferme tous ses toasts (`onKeyStroke` global).
- `SelectValue` ne montre que le libellé d'une option montée avant la valeur : un `Select`
  dont les options arrivent avec sa valeur se remonte (`:key`).
- Une couche qui s'efface (liste, `Select`) reste la couche du dessus jusqu'à la fin de son
  fondu : un Échap aussitôt est pour elle ; un script clavier attend qu'elle soit partie.
- `defineModel` tenu par l'hôte : la valeur relue juste après l'écriture est l'ancienne
  jusqu'au rendu de l'hôte ; un index se calcule sur la liste écrite, pas relue.
- `TreeVirtualizer` : slots typés `Record<string, any>`, lignes clées par leur rang et
  ligne focalisée démontée par la molette : pas pris ; `Tree` se virtualise par
  `useVirtualRows` (ligne du focus gardée montée) autour de `TreeRoot`/`TreeItem`.
- `TreeItem` : nos attributs passent après ceux de `RovingFocusItem` (`tabindex`,
  `data-active` posés par l'arbre gardent l'arrêt de tabulation hors de la fenêtre) ;
  un nom de fonction `valueOf` dans le gabarit est celui de `Object.prototype`.
- Glisser : un `dragenter` non annulé fait du corps la cible (avec un `dragleave`) ; la
  marque d'une cible refusée tient jusqu'à la cible suivante ou la fin du glisser.
- Nom accessible d'une ligne = tout son contenu : `aria-label` court, détail par
  `aria-describedby`.
- `DropdownMenuItem` écrit `aria-disabled` d'après sa prop `disabled`, qui sort aussi
  l'entrée des flèches : une entrée refusée garde `disabled` faux, `aria-disabled` posé par
  la directive de `Menu`, et `select` annulé.
- Tests au clavier : pas d'horloge figée (`page.clock.setFixedTime`) ; Vue ignore un
  événement daté de l'instant où le gestionnaire d'un ancêtre a été posé, et une horloge
  figée rend tous les instants égaux (`e2e/visual/clavier.spec.ts`).

## 7. Clichés à éviter (brief)

Cartes arrondies identiques à ombre grise ; dégradés décoratifs ; icônes colorées sans
sens ; animation d'entrée des listes ; gros titres creux ; couleur sans libellé. Aussi :
marges généreuses de vitrine (l'outil est dense : lignes de 28 px), texte gris trop pâle,
boutons primaires multiples dans une même zone.

## 8. Outillage

- Après chaque édition d'un fichier `web/**`, le hook `.claude/hooks/web-apres-edition.sh`
  passe Prettier, Stylelint et ESLint sur ce fichier ; un échec revient en diagnostic.
- Vérification : `k-web2-check` (Prettier, ESLint, Stylelint, vue-tsc, Vitest, captures) ;
  `k-web2-e2e` (parcours) ; références des captures : `k-web-shots --update`, dans devenv
  seulement, relues dans le diff avant commit.
- Passage ciblé (ADR 0042) : `k-web2-check` part du changement depuis `origin/main`
  (`--base <ref>` sinon ; un agent prend `--base main`) ; lints sur les fichiers
  touchés, vue-tsc et Vitest complets, et seulement les captures, instantanés et
  scripts clavier que le graphe d'imports (`web/v2/tools/impact/`) tire du changement :
  page de catalogue et script clavier d'un composant, maquettes et parties du shell
  qui l'importent. Jetons, CSS de base, configurations, fixtures et tout fichier que le
  graphe ne lit pas relancent tout (« tout, <raison> »). Le
  verdict dit la sélection (« ciblé : N captures sur M ») ; un passage ciblé n'est
  jamais un passage complet. `--all` lance tout : la session principale, sur le
  résultat fusionné, avant chaque push ; les agents ne lancent que le passage ciblé.
- Rendu : catalogue `/_ui` (`?mode=light|dark`, `?densite=compacte|confortable`,
  `?langue=fr|en`) ; MCP `playwright`, `browser_snapshot` d'abord.
- Catalogue : un état = `{ name, description, props }` dans `<Nom>.catalogue.ts`, plus
  `slot` (texte), `demo` (composition), `interaction` (`hover`, `focus`, `press` joués
  avant la capture), `wide` (pleine largeur), `isolated` (couche modale : montrée seule,
  par `?etat=`, et vérifiée par axe sur sa page). Les couches flottantes vont dans
  `providePortalTarget` (le catalogue les garde dans `main`) ; les liens passent par
  `provideLink` (le routeur du shell). Captures : un état par mode, plus la page entière
  en densité confortable ; un survol attend le délai d'une infobulle avant la capture.
- Scripts clavier des composants de P4 : `web/v2/e2e/components/<composant>.spec.ts`
  (projet `visual`, donc `k-web2-check`), sur un état du catalogue ouvert par `openState`
  (horloge réelle) ; l'état `keyboard` d'un composant rassemble ce que le script joue.
- Relectures : sous-agents `ui-reviewer` (maquette, brief, doublons) et `a11y-auditor`
  (motif APG, WCAG 2.2 AA) à la fin de chaque composant, maquette ou écran.
