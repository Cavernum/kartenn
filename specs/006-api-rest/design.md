---
status: implemented
updated: 2026-10-23
---

# 006 — API REST : conception

## Vue d'ensemble

```mermaid
flowchart LR
  nav[Navigateur] -- "cookie __Host-" --> lb
  cli[CLI, MCP, connecteurs] -- "Bearer / Basic" --> lb
  lb[Répartiteur TLS, facultatif] --> stack
  subgraph srv[kartenn-server]
    stack[Pile de couches : identifiant, délestage, corps, transport, authentification, quota, CSRF] --> routes[kartenn-rest : routes, DTO, problèmes, curseurs]
    routes --> svc[kartenn-service : pipeline, lectures, authn, imports, revue]
    jobs[Planificateur de tâches sous bail] --> svc
    svc --> pg[(PostgreSQL)]
    jobs --> pg
  end
```

1. **`kartenn-rest`** (nouvelle crate) : routeur axum, types de requête et de réponse
   (DTO, distincts des types du noyau), conversion des erreurs en problèmes, curseurs,
   filtres, cache, contrat OpenAPI (utoipa). Aucune logique métier : chaque route
   appelle le service ou, pour une lecture sans cas d'usage dans le service, le store
   après un contrôle de droit (fin de la 005).
2. **Pile de couches** (tower) : transverse, dans l'ordre de REQ-006-22.
3. **`kartenn-server`** : compose le routeur, le serveur HTTP (TLS facultatif) et le
   planificateur de tâches dans `app::run`, à côté des relais et du scellement de la 012.

## Changements

### Crates et dépendances

| Crate | Rôle | Dépendances nouvelles |
|---|---|---|
| `kartenn-rest` (nouvelle) | routeur, DTO, problèmes, curseurs, filtres, cache, CSRF, quotas, OpenAPI | `axum` 0.8.9, `tower` 0.5 (`limit`, `load-shed`), `tower-http` 0.7 (`compression-zstd`, `-br`, `-gzip`, `limit`, `timeout`), `utoipa` 6 et `utoipa-axum` 0.3, `governor` 0.10 (GCRA), `serde_json` |
| `kartenn-server` | boucle d'acceptation propre, HTTP/1.1 et HTTP/2 (`hyper-util` 0.1 `auto`), TLS par `tokio-rustls` 0.26 avec `ring` (sans aws-lc, comme la 012), configuration `[http]`, planificateur, câblage | `hyper-util`, `tokio-rustls`, `arc-swap` |
| `kartenn-service` | `authn::seen` (identité juste-à-temps sans événement), `RequestContext` rempli depuis HTTP, `Outcome::Replayed` complété (réponse reconstruite), port `Jobs` | — |
| `kartenn-store-pg` | migration `job` (tâches sous bail), verrou d'idempotence, `transaction_timeout`, lectures paginées par clé | — |
| `kartenn-auth` | usage de clé `Purpose::Cursor` (HKDF, `kartenn/cursor/v1`) | — |

Évaluées le 2026-10-18 (`crate-scout`) : licences MIT ou MIT/Apache-2.0, MSRV ≤ 1.98.
- `http` 1.5 a `Method::QUERY` ; hyper accepte tout jeton de méthode. axum 0.8 n'a pas
  de `MethodFilter` pour `QUERY` : la route `QUERY` passe par `any()` et un contrôle de
  la méthode, et l'en-tête `Allow` des 405 est écrit par kartenn (`any()` le supprime).
  Le passage de `QUERY` en HTTP/2 est vérifié par un test d'intégration.
- `governor` est appelé par une couche propre (`check_key_n` pour le poids, `NotUntil`
  pour `Retry-After`, `retain_recent` et un plafond du nombre de clés contre la
  croissance par clés variées) plutôt que par `tower_governor` (poids fixe, en-têtes
  non standard, pas de purge).
- TLS : boucle d'acceptation sur `tokio-rustls` plutôt que `axum-server` (maintenance
  plus lente) : maîtrise du délai de poignée de main, du nombre de connexions et de
  l'arrêt propre ; rechargement du certificat par un `ResolvesServerCert` sur
  `ArcSwap`.
- Aucun crate Rust mûr ne compare deux documents OpenAPI : comparateur interne.

### Pile de couches (REQ-006-20, 22, 27 à 31, 37)

De l'extérieur vers la route :

| # | Couche | Effet |
|---|---|---|
| 1 bis | Cache de `/v1` (H25) | au retour : `Cache-Control: private, no-cache` si la réponse n'en pose pas ; `Clear-Site-Data: "cache"` sur toute réponse à la déconnexion |
| 1 | Identifiant de requête et trace | UUID v7 toujours généré (un identifiant entrant n'est jamais repris), en-tête `Request-Id` en réponse ; `traceparent` selon REQ-012-7 ; `RequestContext` |
| 2 | Délestage | `LoadShed` à l'extérieur de `ConcurrencyLimit` (dans l'autre ordre, `poll_ready` attend au lieu de refuser) ; `Overloaded` → 503 `Retry-After` par `HandleErrorLayer` |
| 3 | Délai | `TimeoutLayer::with_status_code(503)`, 30 s par défaut jusqu'aux en-têtes de réponse ; `RequestBodyTimeoutLayer` pour la lecture du corps |
| 4 | Transport | adresse cliente et TLS : directs, ou `Forwarded` des proxys de confiance seulement |
| 5 | Limite de corps | `Content-Length` ou flux au-delà de la limite → 413 ; `Content-Encoding` → 415 |
| 6 | Authentification | cookie, Bearer ou Basic → `Principal` ; échec → 401 ; anonyme permis seulement sur les routes publiques |
| 7 | Quota | GCRA par identité (par adresse avant authentification) → 429 |
| 8 | CSRF | méthode non sûre par cookie : `Sec-Fetch-Site`, puis `Origin` → 403 |
| 9 | Route | extraction (syntaxe → 400, type de média → 415), préconditions (428, 412), service (403, 404, 409, 422) |
| 10 | Compression | au retour, sauf réponses marquées « secret » (extension de réponse) |

L'ordre réalise REQ-006-22 : une requête non authentifiée et malformée est arrêtée en 6
(401) avant que la route n'en lise le corps. Le quota vient après l'authentification
pour compter par identité ; avant elle, la couche 7 compte par adresse les requêtes
dont l'authentification échoue, avec le `FailureLimiter` (005) pour les échecs.

### Ressources et routes (REQ-006-1, 4, 11, 12, 16 à 19, 24, 33 à 36)

Toutes sous `/v1`, sauf les sondes. Collections à plat, objet par UUID.

| Domaine | Routes |
|---|---|
| Objets du noyau | `entities`, `sites`, `domains`, `prefixes`, `ranges`, `addresses` : `GET`/`QUERY` collection, `POST` collection, `GET`/`PATCH`/`DELETE` objet, `GET …/{id}/history` |
| Arbre | `GET /v1/prefixes/{id}/children`, `…/ancestors`, `…/occupancy`, `…/next-free?kind=prefix&length=26` ou `kind=address` ; chaque `TreeNode` de `children` et de `domains/{id}/roots` porte `version` et, pour un préfixe, `occupancy` (*amendé par la 021*, A11) |
| Anomalies | `GET /v1/anomalies` ; `POST /v1/anomalies/{id}/acknowledgement` |
| Propriétés | `property-declarations` (filtres `carrier=<sorte>` — sorte du cœur ou type qualifié d'un module parmi ses porteurs — et `q=` — préfixe de la clé ou d'un libellé —, chacun une fois, gardés par le curseur ; *amendé par la 021*, Q-021-27), `property-declarations/{key}/values` ; `GET /v1/<collection>/{id}/properties` (valeurs résolues), `…/properties/{key}/explanation`, `…/properties/{key}/suggestion` ; `GET /v1/property-gaps` (écarts) ; dans un changeset, une valeur de type référence accepte `{"local": n}` comme les `Ref` des opérations (*amendé par la 021*, A13) |
| Changesets | `POST /v1/changesets` (`?simulate=true` → 200 sans écriture) ; `GET` collection et objet ; `GET …/{id}/diff` (décompte, détail paginé) ; `POST …/{id}/validation`, `…/rejection`, `…/withdrawal`, `…/undo` ; `GET /v1/proposals` |
| Imports | `POST /v1/imports` ; `PUT /v1/imports/{id}/chunks/{n}` ; `POST …/start`, `…/resume`, `…/cancel` ; `GET …/{id}` |
| Droits | `roles`, `groups`, `groups/{id}/members` (025), `bindings` (sujet : un groupe kartenn), `issuer-attachments`, `service-accounts`, `service-accounts/{id}/secrets`, `identities` (état, groupes, droits effectifs), `GET /v1/me` (session, groupes, droits effectifs résumés) |
| Audit | `GET`/`QUERY /v1/audit-events` ; `POST /v1/identities/{id}/pseudonymisation` |
| Authentification | `GET /v1/auth/login?issuer=…`, `GET /v1/auth/callback`, `POST /v1/auth/logout`, `POST /v1/auth/breakglass` ; publiques : `GET /v1/auth/issuers` (007) et `GET /v1/auth/native-clients` (amendement 023/A5 : `[{id, discovery_url, client_id, audience, scopes, device}]`, client public des applications natives des seuls émetteurs configurés avec `native_client_id`, sans secret) |
| Exploitation | `GET /v1/capabilities`, `GET /v1/openapi.json`, `PUT /v1/log-filters/{output}` ; `/health/live`, `/health/ready` |

- Les actions d'un changeset sont des sous-ressources en `POST` (RFC 9205 §4.5 : une
  action non idempotente est un `POST`) ; elles exigent `If-Match` (ETag du changeset =
  son état), comme `PATCH`.
- Les morceaux d'import sont des `PUT` à numéro explicite : un renvoi identique est
  idempotent par nature (H9) ; un contenu différent sous le même numéro → 409.
- Les routes de connexion sont publiques ; `logout` exige la session et le contrôle CSRF.
- **Anomalies (arbitrage du 2026-10-18)** : la liste ne montre que les anomalies dont
  l'objet est lisible par l'appelant ; l'acquittement exige la permission
  `core.anomaly.acknowledge` (nouvelle, catalogue 005) sur l'objet de l'anomalie, un
  `motive` (membre réservé, sinon 422 `motive-required`), et enregistre un événement
  d'audit ; il n'exige pas `If-Match`, l'acquittement étant lié à la version courante
  de l'objet (REQ-002-36). Une anomalie d'un objet invisible répond 404.
  Paginée par curseur signé (021-29, REQ-021-35) : ordre d'ouverture puis identifiant,
  lue à l'état courant à chaque page (pas de `valid_at` ni d'`as_of`, refusés à la
  première page), filtres `rule`, `domain`, `entity` dans le curseur ; requête par clé
  (`(opened_at, id) > (…)` seulement quand une page suit, pour garder le prédicat
  indexable) et `LIMIT page_size + 1`.
- **Propriétés (arbitrage du 2026-10-19)** :
  - déclarations et listes de valeurs : lisibles par tout appelant authentifié (un
    schéma, pas une donnée ; lecture non auditée), datées, paginées par clé ; une
    déclaration `{id, key, type, params, cardinality, carriers, inherit, sensitive,
    expected}` (`expected` `{source, mode}` ou `null`), `links.values` ; les valeurs
    d'une clé inconnue → 404, d'un type autre que `enum` → 409 ;
  - valeurs résolues (`…/{id}/properties`) : celles de la lecture de l'objet, datées
    (`valid_at`, `as_of`), `{properties: {clé: valeur | null}, masked: [clés]}` (`null` :
    « sans valeur » explicite ; une valeur sensible sans `prop.<clé>.read` est absente et
    sa clé dans `masked`, REQ-005-21) ; ETag faible du contenu ; *ajouté par la 021
    (11p1, Q-021-23)* : `sources: {clé: {origin, inherited, provenance}}`, la source de
    chaque valeur rendue (`origin` le nœud `{kind, id, href}` qui porte l'assignation,
    l'objet ou l'origine dont il hérite, `null` s'il n'est pas lisible ; `inherited` vrai
    quand ce porteur est un autre objet ; `provenance` comme l'explication) ; une clé de
    `masked` n'en a pas ;
  - explication : objet gardé comme ses sous-ressources (404), propriété non déclarée à
    la date → 404 ; `{property, value, masked, origin, chain, provenance, replaces}`,
    nœuds `{kind, id, href}` ; un nœud de la chaîne que l'appelant ne lit pas vaut
    `null` (sa position reste, son existence n'est pas divulguée, REQ-005-19) ; valeur
    sensible sans droit : `value` et `replaces.value` `null`, `masked: true` ; lecture
    auditée (`data.objects.read`, plus `data.sensitive.read` si la valeur est rendue) ;
  - suggestion : le registre des sources (`Sources`) est passé à l'`Api`, vide tant
    qu'aucun module n'en fournit ; calculée sur l'état courant à `valid_at` (`as_of`
    donné → 400) ; `{property, suggestion: {values, explanation} | null}`, masquée et
    auditée comme l'explication ;
  - écarts : `GET /v1/property-gaps?property=…&domain=…&entity=…&object=…` (`object`
    *ajouté par la 021*, 11p1, Q-021-23, comme A37 pour `/v1/anomalies` : un objet
    illisible donne une liste vide, comme un inconnu), les anomalies
    ouvertes de la règle `prop.resolution.expected_mismatch` dont l'objet est lisible,
    `{id, property, object, message, opened_at}`. Leur message cite la valeur résolue :
    pour une propriété sensible sans `prop.<clé>.read`, il est remplacé par un texte
    générique, ici comme dans `/v1/anomalies`. Paginés comme `/v1/anomalies`
    (021-29) ; le filtre `property` passe en SQL (préfixe `<clé>:` du message de la
    règle) pour que la page soit coupée après lui.
- **Cycle d'un changeset (arbitrage du 2026-10-19, 006-17)** :
  - lecture : `GET /v1/changesets/{id}`, `GET /v1/changesets` et `GET …/{id}/diff`
    exigent `core.changeset.read`, nouvelle permission du catalogue 005, globale
    uniquement (accordée sur l'objet sentinelle `CHANGESETS`) ; sans elle → 403
    `forbidden` et `authz.access.denied`, avant toute recherche (un changeset absent
    n'est pas un oracle) ; changeset absent → 404. Chaque lecture est auditée
    (`data.objects.read`, cible `changeset`) ;
  - masquage (REQ-005-21) : dans les opérations, les `values` d'une affectation d'une
    propriété sensible valent `null` et l'opération porte `masked: true`, sauf
    `prop.<clé>.read` sur l'objet (propriété ou objet en référence locale : toujours
    masqué) ; dans le différentiel, `before` et `after` d'une propriété sensible sans ce
    droit valent `null`, `masked: true`, dans le détail comme dans le décompte (qui
    porte aussi les valeurs) ; une entrée du décompte n'est rendue que si l'appelant a
    le droit sur chacun des objets qu'elle compte ; une valeur sensible rendue est auditée
    (`data.sensitive.read`). Le condensat d'un secret de compte de service
    (`secret.digest`) n'est jamais rendu ; les messages de violation sont masqués comme
    dans la réponse d'une soumission ;
  - représentation : `{id, state, kind, author, validator, motive, valid_from, valid_to,
    submitted_at, applied_at, expires_at, policy, rejection, operations, violations,
    diff, cascaded, links: {diff}}` (`diff` : le décompte journalisé ; `violations` :
    erreurs puis avertissements, avec `operation` et `pointer` comme en 006-14). ETag
    fort `"<état>"` (`"pending"`, `"applied"`…) ;
  - liste : `GET /v1/changesets?state=…&author=…` (chaque filtre au plus une fois, un
    état du schéma, un auteur UUID ; `valid_at` ou `as_of` → 400), tri par temps
    système (`submitted_at`) décroissant puis UUID décroissant, curseur lu à l'état
    courant à chaque page (comme 006-13b), migration 0038 d'index `(submitted_at, id)` ;
    élément `{id, href, state, kind, author, motive, submitted_at}` ;
  - différentiel : `GET …/{id}/diff?property=…` → `{counts, items, links: {next}}`,
    `counts` le décompte journalisé, `items` `{property, object, before, after,
    masked}` dans l'ordre `seq` du journal, curseur sur `seq` ; `object` et chaque objet
    d'une valeur de type référence résumés (REQ-006-42, 006-33g2), lus aux dates de la
    route, un objet fermé depuis tel que le changeset l'a laissé (début de sa période) ou,
    fermé par lui, tel qu'il l'a trouvé (l'instant d'avant), jugé là où il était alors ;
    l'échantillon d'une simulation (`sample`) de même, ses valeurs restant du texte JSON ;
  - propositions : `GET /v1/proposals`, celles que l'appelant peut valider (REQ-004-43,
    sans `core.changeset.read`), plus anciennes d'abord, curseur sur `(submitted_at,
    id)` ; élément comme dans la liste, plus `required` (`[{permission, objects}]`) ;
  - actions : `POST …/validation`, `…/rejection` (`{motive}` obligatoire, sinon 422
    `motive-required`), `…/withdrawal`, `…/undo` ; seule `undo` exige
    `core.changeset.read` (elle lit le changeset pour l'inverser). `If-Match`
    obligatoire : absent ou `*` → 428 ; une étiquette qui n'est pas l'état courant →
    412 ; l'état attendu est `"pending"` (validation, rejet, retrait) ou `"applied"`
    (annulation). Changeset absent → 404 ; décidé entre-temps → 409 `conflict`. Auteur
    qui valide ou rejette, validateur sans le droit, non-auteur qui retire → 403
    (`changeset.approval.self`, `changeset.approval.forbidden`,
    `changeset.state.not_author`, audités) ;
  - réponses : validation appliquée → 200, corps de soumission et `Link` vers le
    changeset ; revalidation échouée → 422 `changeset-refused` avec les violations ;
    rejet et retrait → 200 `{changeset, state}` ;
  - annulation : inverse généré (REQ-004-34) ; s'il a des conflits (objets ou droits
    écrits depuis, REQ-004-35) → 409 `undo-conflict`, extension `conflicts` :
    `[{kind, id, property, by}]` puis `[{row, by}]` pour les droits ; sinon soumis par
    le pipeline sous les droits de l'appelant : 201/202/422 comme `POST /v1/changesets`,
    `Location` et `Link` vers le nouveau changeset, plus `undoes` et `unsupported`
    (`[{kind, id}]`, ce qui n'est pas annulé) dans le corps ; `?simulate=true` → 200,
    la réponse de simulation plus les `operations` de l'inverse, rien d'écrit.
- **Opérations rendues (H24, REQ-006-43, tâche 006-33g3b ; spec validée par
  l'utilisateur le 2026-12-11, non implémentée ; Q-H24-7 et Q-H24-8 tranchées le
  2026-12-12 par la session principale, à confirmer par l'utilisateur)** :
  - schéma de réponse : `ChangesetDto.operations` et `operations` d'une annulation
    simulée quittent le composant `Operation` (qui reste celui des requêtes, inchangé,
    champs inconnus refusés) pour `RenderedOperation` : `oneOf` des variantes de
    `Operation`, où chaque `Ref` devient `RenderedRef` (`Summary` | `{local}`) et chaque
    identifiant nu d'un objet du référentiel un `Summary` (`set_approval_policy.domains`,
    les objets de `BindingScope`), plus la variante `MaskedOperation`. Le schéma est
    dérivé de celui des requêtes à la génération du contrat (une table des membres qui
    nomment un objet, par opération), non recopié à la main : une opération ajoutée aux
    requêtes l'est aux réponses, et un test compare les deux listes de variantes. Les
    identifiants nus qui restent (`expected`, une version ; `account`, `identity`,
    `secret`, `unbind.id`, `remove_member.id`, des lignes des droits ; `restore.before`)
    sont exemptés un à un dans `UNSUMMARISED`, avec leur raison ; les exemptions
    `Ref {id}` et `Operation *` disparaissent ;
  - forme masquée : `{"masked": true}`, sans `op` ni aucun autre membre, au rang de
    l'opération (les pointeurs `/operations/n` des violations restent justes). Le
    masquage d'une valeur sensible (REQ-005-21) ne change pas et garde `op` ; un client
    distingue les deux par la présence de `op` ;
  - ce qu'une opération touche, par famille (elle est masquée dès qu'un seul de ces
    objets est illisible, inconnu ou absent ; `within` suit l'opération qu'il porte) :
    1. sur un objet existant du noyau ou d'un module (`close`, `rename`, `restore`,
       `expect`, `update_*`, `move_*`, `bind_external`, affectations de propriétés,
       opérations des modules) : l'objet visé et les objets où elle le place (`domain`,
       `parent`, `group`, `owner`, ancre) ; lus aux dates de la lecture, un objet fermé
       depuis jugé là où il vivait (`Summaries::or_closed`, comme le différentiel,
       33g2). Une opération d'un module, VLAN du cœur compris, n'est lue que par ce
       que son module déclare (Q-H24-8) : sans déclaration, elle est masquée pour
       tous ;
    2. création (`create_*`) : l'objet créé, jugé sur l'emplacement que l'opération
       nomme, que le changeset soit appliqué ou non (Q-H24-5 et Q-H24-7) : la
       permission `<type>.read` de l'appelant sur ce placement (domaine d'un préfixe,
       parent d'une entité, groupe d'un VLAN), ou globale pour un objet sans placement
       (domaine, entité racine). Un changeset en attente, rejeté, retiré, expiré ou
       simulé n'a pas créé l'objet ; un changeset appliqué l'a créé, mais le journal ne
       garde pas l'identifiant créé par chaque `local` (Q-H24-7). Limite : la création
       d'un objet déplacé depuis reste lue à son emplacement d'alors ; qui lit cet
       emplacement lit la création d'un objet sorti de sa portée, qui ne lit que le
       nouveau ne la lit pas ;
    3. par référence locale (`{"local": n}`, cible ou placement) : lisible si
       l'opération qui crée `n` l'est ; la chaîne se suit jusqu'à un objet existant ;
    4. objets cités sans être écrits (valeur d'une propriété de type `ref`, `scope`
       d'une liaison, `domains` d'une politique, `entity` d'un rattachement) : résumés
       selon REQ-006-42 (`{id}` si illisibles), sans masquer l'opération ;
    5. propriétés (`declare_property`, valeurs de liste, sensibilité, obligations,
       valeur attendue) : une déclaration se lit sans droit
       (`GET /v1/property-declarations`), ces opérations ne sont jamais masquées ; une
       `property` reste `{id}` (une déclaration n'a pas de résumé) ;
    6. droits (rôles, liaisons, groupes, membres, rattachements, politiques
       d'approbation, comptes de service, secrets, état d'une identité) : aucun objet du
       référentiel visé ; lisibles avec `core.rbac.read`, masquées sans ;
  - lisibilité au moment de la réponse, pour tout appelant, auteur compris (comme le
    rejeu, REQ-006-15) : un droit retiré depuis masque ce que l'auteur a écrit ;
  - annulation simulée : les `operations` de l'inverse suivent la même règle (l'inverse
    est soumis sous `….edit`, qui ne donne pas la lecture) ;
  - conséquences pour les clients : des opérations lues ne se resoumettent plus telles
    quelles (un résumé est refusé en entrée, une opération masquée ne se reconstruit
    pas) ; `ChangesetView` (`web/v2/shell/src/changesets/`) montre une ligne « Opération
    illisible pour vous » à son rang, et `typeOfOperation` (`model.ts`) rend `null` pour
    elle, comme déjà pour une opération des droits ou d'un module (le serveur seul sait
    ce qu'elle demande) ; les deux SDK (`web/sdk`, `web/v2/sdk`) régénèrent
    `schema.d.ts` et gardent le type `Operation` pour les écritures, `RenderedOperation`
    pour les lectures ; le client Python ne lit les opérations qu'en dictionnaires, seul
    son instantané du contrat change ;
  - questions tranchées par l'utilisateur le 2026-12-11 (formulaire de la session
    principale) : la proposition (a) de chacune est retenue. Q-H24-3 : la lecture seule
    démasque, la documentation des rôles livrés doit dire qu'un approbateur a besoin de
    la lecture des objets qu'il valide. Le libellé des questions reste pour mémoire :
    - Q-H24-1, forme masquée. (a) `{"masked": true}` seul (proposé) ; (b) garder `op`
      (`{"op": "close", "masked": true}`) : l'écran dit ce qui se fait et quelle
      permission manque, mais `create_prefix` ou `close_role` disent le genre, la fuite
      que H24 ferme ; coût égal.
    - Q-H24-2, l'auteur. (a) jugé comme tout lecteur, au moment de la réponse
      (proposé) ; (b) l'auteur lit toujours ses opérations : plus simple à comprendre,
      mais un droit retiré laisse lire, à rebours de REQ-006-15.
    - Q-H24-3, l'approbateur. Qui tient `….apply` sans `….read` sur un objet valide un
      changeset dont il ne lit pas l'opération. (a) rien de plus, la lecture seule
      démasque (proposé) ; (b) `apply` ou `approval.self` démasquent aussi : une
      seconde règle de lisibilité, propre aux changesets, à écrire dans la 005.
    - Q-H24-4, objets cités (famille 4). (a) résumés sans masquer (proposé) ; (b) une
      opération qui cite un objet illisible est masquée aussi : plus strict, mais une
      affectation lisible disparaît pour une seule valeur de référence illisible.
    - Q-H24-5, créations d'un changeset non appliqué (famille 2). (a) juger sur le
      placement (proposé) : demande à l'autorisateur « l'appelant lirait-il un `<type>`
      placé ici », ce que la vérification des écritures fait déjà pour `edit` ; à
      vérifier aussi que le journal garde l'identifiant créé par chaque `local` d'un
      changeset appliqué ; (b) toujours masquer une création non appliquée sans la
      lecture globale du type : simple, mais un éditeur à portée ne relit pas sa propre
      proposition.
    - Q-H24-6, hors du changeset lu. Les brouillons (`GET /v1/drafts/{id}`,
      `DraftOperations`) servent les opérations écrites à leur seul auteur : (a) les
      laisser telles qu'écrites, corps que l'auteur réédite et resoumet (proposé) ;
      (b) même règle. Le 409 `undo-conflict` (`conflicts` `[{kind, id, …}]`) et le
      titre d'un changeset dans la liste (`motive`) ne sont pas couverts ici (33g5).
  - questions tranchées par la session principale, à confirmer par l'utilisateur
    (délégation du 2026-12-11) : Q-H24-7 et Q-H24-8 ;
  - Q-H24-8, tranchée le 2026-12-12 : ce que touche une opération d'un module est
    déclaré par le module, fermé par défaut. (a), écartée, lisait le corps par sa
    forme (`{id}` ou `{local}` : cible sous `id`, placement ailleurs) : une opération
    qui nomme sa cible par une clé texte (`policy.environment.close {key}`,
    `policy.value.describe`) ou par un UUID nu des membres `completed` que le module
    ajoute et que le journal garde (`existing`, `owner`, `machine`, `owner_property`,
    `site_property` ; `ModuleHandler::prepare` : « the completed operation is the one
    the changeset records ») n'a rien à juger et sortirait en clair. (b), retenue :
    chaque module déclare, par `OperationType`, les membres qui portent la cible,
    l'emplacement (celui qui porte le `<type>.read` d'une création), les objets cités
    et les identifiants qui ne sont pas des objets du référentiel (amendement de
    l'ADR 0026, tâche 33g3b1b). Une opération de module sans déclaration, ou qui porte
    un membre en forme d'UUID, de `{id}` ou de `{local}` non déclaré, est masquée pour
    tous ; les objets cités déclarés suivent Q-H24-4 (a) (`{id}` sans masquer). Tant
    que la 33g3b1b n'est pas livrée, toute opération de module est masquée
    (`rendered.rs`, `Family::Undeclared`) ;
  - Q-H24-7, tranchée le 2026-12-12 : option (a), toute création, appliquée ou non, est
    jugée sur l'emplacement qu'elle nomme (famille 2) ; journaliser l'identifiant créé
    par chaque opération, l'option (b), est inscrit après la v0.2 (tâche 006-44,
    schéma). Le libellé reste pour mémoire (constat du 2026-12-11, par lecture) : le
    journal
    ne garde pas l'identifiant créé par chaque `local`. `changeset_operation` ne porte
    que `(changeset_id, ordinal, payload)`, l'opération telle qu'écrite (migration 0003,
    `kartenn-store-pg/src/write.rs` ≈ 1000) ; les objets créés ne se retrouvent que par
    leur colonne `changeset_id`, table par table, sans rang (`undo.rs` `touched_sql`).
    La famille 2 ne peut donc pas juger « l'objet lui-même » d'un changeset appliqué
    telle qu'écrite. (a) juger toute création, appliquée ou non, sur le placement
    qu'elle nomme, comme Q-H24-5 (proposé) : aucune migration, une seule règle ; une
    création reste lue là où elle a été faite même si l'objet a été déplacé depuis.
    (b) journaliser `local` → identifiant (migration, écriture du pipeline, lecture) :
    juge l'objet tel qu'il est, mais change le schéma et ne vaut pas pour les
    changesets déjà appliqués.
- **Droits (arbitrage du 2026-10-19, 006-18)** :
  - lecture : rôles, liaisons, rattachements, comptes de service et identités exigent
    `core.rbac.read`, nouvelle permission du catalogue 005, globale uniquement
    (accordée sur l'objet sentinelle `RBAC_OBJECT`) ; sans elle → 403 `forbidden` et
    `authz.access.denied`, avant toute recherche ; chaque lecture est auditée
    (`data.objects.read`, cible `rbac`). État courant seulement (`valid_at`, `as_of` →
    400), collections paginées par curseur sur leur clé ;
  - écritures comme les routes par ressource (006-16) : un changeset d'une opération
    d'administration (005), membres réservés `motive`, `valid_from`, `valid_to`,
    réponses 201/200, 202 sous une politique, 422 et `Link` vers le changeset ; les
    contrôles sans escalade sont ceux du pipeline (REQ-005-25, 26). Pas d'`If-Match` :
    la version d'objet (0037) ne couvre que les objets du noyau ;
  - rôles : `{key, href, label, builtin, entries}` ; `GET /v1/roles`, `GET`/`PUT`/
    `DELETE /v1/roles/{key}` ; `PUT {label, entries}` remplace le rôle (201 s'il est
    créé, 200 sinon), `DELETE` le clôt avec ses liaisons ;
  - groupes (spec 025, REQ-025-11) : `{id, href, key, labels, builtin, members,
    bindings}` (les deux derniers : décomptes courants) ; `GET /v1/groups` (par clé),
    `POST /v1/groups {key, labels}` → 201 et `Location` (409 si la clé est prise),
    `GET`/`PATCH` (Merge Patch `{labels}`, la clé ne change pas)/`DELETE
    /v1/groups/{id}` (clôt le groupe, ses appartenances et ses liaisons) ; membres :
    `{id, href, kind, identity, name, issuer, group, valid_from, valid_to}`, `kind`
    `identity` ou `idp_group` ; `GET`/`POST /v1/groups/{id}/members` (`{identity}` ou
    `{issuer, group}`, 201 et `Location`), `GET`/`DELETE
    /v1/groups/{id}/members/{member}` (l'appartenance, par son identifiant). Les
    libellés d'un groupe entrent au dictionnaire `GET /v1/labels` (espace `group`, servi
    à un lecteur des droits et, pour ses groupes, à chacun) et en changent la révision ;
  - liaisons : `{id, href, group, role, scope, valid_from, valid_to}`, `group` (clé du
    groupe kartenn) et `scope` dans la forme de l'opération `bind` ; `GET
    /v1/bindings[?group=<clé>]`, `POST /v1/bindings` → 201 et `Location`,
    `GET`/`DELETE /v1/bindings/{id}` ;
  - rattachements : `{issuer, entity}` (`entity` `null` : partout) ; `POST
    /v1/issuer-attachments` → 201 ; `DELETE /v1/issuer-attachments?issuer=…[&entity=…]`
    (un émetteur est une URL : la requête l'identifie, sans encodage dans le chemin) ;
  - comptes de service : `{id, href, name, disabled, secrets: [{id, key_id,
    created_at, expires_at, revoked}]}`, jamais le condensat ; `POST
    /v1/service-accounts {name, expires_at}` → 201, `Location` ; `POST …/{id}/secrets
    {expires_at}` → 201 ; `DELETE …/{id}/secrets/{secret}` révoque. Le serveur génère le
    secret (`kartenn_auth::secrets::generate`), seul le condensat entre dans le
    changeset ; la réponse de création ou d'ajout, appliquée (201) ou en attente (202),
    porte `secret: {id, value, expires_at}` une seule fois, réponse `Secret` (`no-store`,
    jamais compressée) ; un rejeu par `Idempotency-Key` ne le rend plus (l'empreinte
    de la requête omet l'identifiant et le condensat du secret, tirés à chaque envoi) ;
  - identités : `{id, href, kind, name, issuer, disabled, revoked_after}` ; `GET
    /v1/identities`, `GET /v1/identities/{id}`, `PATCH` (Merge Patch) `{disabled,
    revoke_sessions}` ; la fiche (`GET …/{id}`) ajoute `groups` et `bindings` comme
    `GET /v1/me`, et `last_login_idp_groups` (`[string]`, toujours présent, `[]` sans
    connexion) : les groupes de l'émetteur de sa dernière connexion, écrasés à chaque
    connexion, sans sa date (005/K3 amendée ; 025, Q-025-1), qui expliquent une
    appartenance par groupe de l'IdP. Ces noms révèlent l'organisation interne : ils ne
    sont servis qu'au lecteur des droits (`core.rbac.read`, garde de toute la fiche) ;
    la personne lit les siens, ceux de sa session, dans `idp_groups` de `GET /v1/me` ;
  - `GET /v1/me` (route de 005, sans permission ni audit) : `name`, `idp_groups` (les
    groupes de l'émetteur de la session ou du jeton), `groups` (`[{key, via}]`, les
    groupes kartenn, une entrée par appartenance, `via` = `direct` ou le groupe de
    l'émetteur qui la donne ; 025), `bindings` (`[{group, role, scope}]`, les liaisons
    effectives, par le groupe qui les donne), `global_permissions` (celles des liaisons
    globales) et `session.expires_at` (fin de session, par inactivité ou durée absolue ;
    `session` reste `null` hors session cookie) ; `session.absolute_expires_at` donne la
    fin par durée absolue seule (*amendé par la 021*, A14). La 025 a renommé `groups` (groupes de
    l'émetteur) en `idp_groups` : pas de compatibilité avant la première version.
- **Audit et exploitation (arbitrage du 2026-10-19, 006-19)** :
  - journal : `GET /v1/audit-events?from=…&to=…&name=…&actor=…&object=…` et `QUERY
    /v1/audit-events` (corps JSON, mêmes critères, chacun facultatif ; `from`/`to` en
    RFC 3339 avec décalage, `actor`/`object` UUID) exigent `core.audit.read`
    (REQ-012-17) ; sans elle → 403 `forbidden` et `authz.access.denied`. État courant
    seulement (`valid_at`, `as_of` → 400). Un événement est la ligne exportée telle
    quelle (`audit.event`, avec `seq`) ; tri par `seq` décroissant, curseur opaque sur
    `seq` (`limit` jusqu'à 1000, 100 par défaut), `{items, links: {next}}`. Chaque page
    est auditée `audit.events.read` (critères, nombre) ;
  - export : la même route sous `Accept: application/x-ndjson` rend toute la sélection,
    un événement par ligne, en flux lu par pages internes (pas de curseur ni de
    `limit`) ; un seul `audit.events.read` avec les critères et le nombre total, écrit
    avant le flux (son nombre est celui de la sélection au moment de l'audit), même
    permission ;
  - pseudonymisation : `POST /v1/identities/{id}/pseudonymisation {motive}` exige
    `core.identity.pseudonymise`, nouvelle permission du catalogue 005, globale ; sans
    elle → 403 et `authz.access.denied`, avant toute recherche. Immédiate, sans
    condition de départ ni de délai (le traitement par lot de REQ-004-33 reste) ;
    `motive` obligatoire (422 `motive-required`). Personne inconnue → 404 ; compte de
    service → 409 `conflict` ; déjà pseudonymisée → 200 sans effet ni nouvel événement.
    L'événement `person.identity.pseudonymised` (acteur, motif) est écrit dans la transaction de
    la pseudonymisation ; réponse 200, l'identité (forme de `GET /v1/identities/{id}`) ;
  - recherche de changesets (REQ-004-32) : `GET /v1/changesets` gagne, par ajout
    (REQ-006-33), `object` (UUID : changesets qui ont écrit l'objet, version courante
    ou historique), `from` et `to` (temps de soumission, `from` inclus, `to` exclu,
    RFC 3339 avec décalage) et `retroactive` (`true`/`false`), chacun au plus une fois ;
  - filtres de log : `PUT /v1/log-filters/{output} {filter, ttl}` (`ttl` en secondes,
    3600 par défaut, 86 400 au plus) exige `core.observability.admin` ; sortie non
    configurée → 404 ; filtre qui ne s'analyse pas ou durée hors bornes → 422
    `invalid-override` ; 200 `{output, filter, expires_at}`. Chaque instance applique la
    surcharge à sa prochaine lecture et revient d'elle-même à la configuration à
    l'échéance (REQ-012-27).

### Représentations et DTO (REQ-006-2, 3, 13)

- Un DTO par type d'objet dans `kartenn-rest`, dérivé du type du noyau par `From` ; le
  schéma OpenAPI se dérive du DTO. Les types du noyau restent libres d'évoluer.
- Résumé d'un objet lié : `{ id, <clé naturelle>, href }`, lu par la même requête
  (jointure fixe). Liens : `links.self`, `links.history`, et les liens de navigation.
- **Un résumé se lit, une référence s'écrit par son identifiant** (H23, REQ-006-42,
  tâche 006-33d) : la forme lue d'un lié n'est pas celle qu'une écriture attend
  (`{id}`, ou l'enveloppe d'un lié de genre variable comme l'hôte d'une machine,
  `{machine|cluster: {id}}`, quand la lecture rend `{id, kind, label, href}`, sans
  `kind` pour un hôte illisible : une enveloppe dirait son genre). Un client qui renvoie
  un tel membre tel que lu est refusé : 422, `invalid-member` et `pointer` vers le
  membre par une route par ressource, violation `<module>.operation.invalid` qui le nomme
  par `POST /v1/changesets` ; le détail dit la forme attendue (tâche 006-33f3).
- **Garde du contrat** (tâche 006-33f3, `rest/tests/it/contract.rs`) : dans le contrat de
  référence, modules compris, tout schéma atteint depuis une réponse ou depuis la donnée
  d'un événement (`x-kartenn-events`), en suivant `$ref`, `allOf`, `oneOf`, `anyOf`,
  `prefixItems`, `items`, `additionalProperties` et `properties`, est relevé s'il porte
  un objet au seul membre `id` de format `uuid` (`{id}`), un membre de format `uuid`
  autre que `id` (identifiant nu, seul, en tableau ou nullable), ou un objet à `id` de
  format `uuid` sans autre membre que `kind`, `type` et `href` (référence sans
  libellé) ; chaque relevé doit figurer dans `UNSUMMARISED` avec sa raison (ce qui n'est
  pas un objet du référentiel : version, identité, changeset, groupe des droits ; une
  donnée d'un flux ; ou le renvoi à la tâche qui le résumera : 33g, 42), et une
  exemption qui ne sert plus fait échouer la garde. **Ce que l'inverse d'un changeset ne
  restaure pas** (`Unsupported`, `unsupported` d'une annulation ; tâche 006-33g3a) reste
  `{kind, id}`, exempté : ce n'est jamais un objet du référentiel, mais une déclaration
  de propriété (`property`), une valeur de liste fermée (`enum_value`), une liaison des
  droits dont le groupe a disparu (`binding`), ou le changeset annulé lui-même sous le
  nom d'une opération sans inverse (`create_service_account`, `add_service_secret`,
  `revoke_service_secret`, `set_identity_state`, `rbac_migration`) ; aucun n'a de résumé
  ni de lisibilité par objet. **Les corps d'un flux sont exemptés
  des résumés** (arbitrage du 2026-11-16, tâche 006-33f1, option B) : un flux lisible est
  servi tel quel à tout lecteur du flux (027/REQ-027-2, qui prime ici sur REQ-006-42) ;
  ses extrémités (sorte, identifiant, valeur ou adresses à la date), son service, son
  entité, son état, sa synthèse, son tri et ses évaluations enregistrées (adresses de la
  paire, règle décisive, conditions non remplies), une non-conformité (flux, entité,
  règle et sa clé) sont des données du flux, rendues par identifiant, ni résumées ni
  réduites selon ce que le lecteur lit : un résumé y porterait un `label` (nom d'une
  machine ou d'une interface, slug d'une entité), une donnée de l'objet que seule sa
  route sert, sous sa permission de lecture. La garde nomme ces membres un à un
  (`FlowEvaluation`, `FlowTriage`, `FlowNonconformity`), en citant REQ-027-2 ;
  `fields` (`Object`) lui échappe et porte de même les identifiants du service et de
  l'entité. Elle ne voit pas : les corps des requêtes, les valeurs libres
  (`Object` : valeur d'une propriété, différentiel, détail d'une ligne de rapport), un
  identifiant dont le schéma ne dit pas le format, un objet nommé par un membre autre
  que ceux-là (un `name`, une clé propre) qu'elle tient pour un libellé. Pour ces
  valeurs libres, l'explication et la suggestion d'une valeur de type référence la
  résument (`ExpectedValue`) ; l'historique d'un objet de module résume `parent` et
  `domain` ; un nœud d'une explication (`NodeRef`) et une extrémité du graphe
  (`GraphNode`), déjà réduits à ce que l'appelant lit, portent leur `label`.
- Valeurs canoniques en sortie (préfixes et adresses, REQ-002-6), dates RFC 3339 en UTC.
- **Objets du noyau (arbitrage du 2026-10-18)** : `domains` `{id, slug}`, `entities`
  et `sites` `{id, slug, parent}`, `prefixes` `{id, domain, value, nature,
  point_to_point, anycast, public}`, `ranges` `{id, domain, first, last, usage,
  public}`, `addresses` `{id, domain, value, usage, public}` ; `domain` et `parent` sont
  des résumés `{id, slug, href}` (`parent` vaut `null` à la racine), réduits à `{id}`
  pour un lié que l'appelant ne lit pas ou absent aux dates (H23, REQ-006-42 ; la
  lisibilité des liés d'une page s'obtient par une autorisation groupée). Les propriétés ne
  sont pas dans l'objet : `links.properties` mène aux valeurs résolues (006-13). Filtres
  de clé naturelle : `slug` ; `parent` (slug) pour les entités et les sites ; `domain`
  (slug) et `value` (`first` pour une plage) pour les objets d'adressage ; une valeur
  répétée vaut « l'une de ». `domain` et `parent` ne retiennent qu'un lié que l'appelant
  lit aux dates de la lecture (prédicat de lecture dans la requête qui résout la clé) :
  la clé d'un lié illisible répond comme une clé inconnue, mêmes octets (tâche 35). Les
  listes sont triées par clé naturelle puis UUID.
- **Historique** : `GET …/{id}/history` rend `{items: [{valid_from, valid_to,
  asserted_from, asserted_to, changeset: {id, href}, motive, author: {id, href, name},
  object}]}` (`valid_to` et `asserted_to` `null` quand ouverts ; `motive` et `author`,
  ceux du changeset, l'auteur lu dans les identités à chaque lecture, jamais recopié,
  si bien qu'une personne pseudonymisée s'y lit « personne #… » (REQ-004-33) ; l'un et
  l'autre servis à qui lit l'objet, sans `core.rbac.read` ni `core.changeset.read`
  (021-11p2, Q-021-24, 29, 30) ; de même pour l'historique d'un objet de module, d'un
  VLAN ou d'un groupe de VLAN, schéma `ModuleVersion`, 021-11p8), trié
  par début de validité puis d'assertion ;
  lisible si l'objet l'est aujourd'hui (sinon 404), audité comme une lecture.
  `valid_at` donné ne garde que les versions valides à cette date (toutes leurs
  assertions), sur toutes les pages : la clé du curseur le porte. À un `as_of` passé,
  l'historique est celui connu alors : versions assertées à `as_of`, et une version
  retirée après `as_of` rendue avec `asserted_to` `null` — rien de postérieur ne
  transparaît (006-12e). Ses auteurs étant lus dans les identités au présent,
  l'historique est servi `private, no-cache` avec un ETag même au passé figé, pour
  qu'une pseudonymisation atteigne les caches (021-11p2 ; depuis H25, la règle de toute
  lecture, REQ-006-6). Les liés d'une version (`parent`, `domain`) sont résumés tels qu'ils étaient
  au début de cette version (`valid_from`), lisibles aujourd'hui (H23) : un lié renommé ou
  clos depuis garde la clé qu'il avait alors. Écart sous `as_of` (tâche 33i) : l'historique
  d'un objet de module, d'un VLAN ou d'un groupe lit la clé du lié telle qu'assertée à
  `as_of` (lecture bitemporelle, une requête pour toutes les paires lié-date de la page,
  `natural_keys_at`) ; celui du noyau la lit dans la croyance courante (jointure sur la
  table courante, `l.valid_period @> lower(h.valid_period)`), si bien qu'une correction
  rétroactive postérieure à `as_of` y transparaît. La lecture bitemporelle est la juste :
  le noyau s'y alignera (reste de la 33i).
- **Version dans le corps (H21)** : tout objet du noyau ou d'un module, lu par
  identifiant ou dans la page de sa collection, porte `version` (UUID du dernier
  changeset qui l'a écrit, lui ou ses propriétés ; la part propre de l'ETag). Le kit
  l'ajoute (`dated::with_version` dans `respond_object`, `kit::versioned` pour une page,
  une requête `read::versions` par page) et l'assemblage du contrat le déclare
  (`readOnly`, non obligatoire : le même schéma montre l'objet ailleurs sans version).
  Un `PATCH` du noyau qui l'écrit → 422.
- Membres réservés des corps d'écriture : `motive` (obligatoire), `valid_from`,
  `valid_to` ; jamais confondus avec des champs de l'objet (le noyau n'a aucun champ de
  ce nom ; un test du contrat le garantit).
- **`null` et absent (question ouverte H13a, tranchée)** : dans les objets du noyau,
  aucun champ ne distingue `null` d'absent. Dans les propriétés, deux gestes diffèrent :
  retirer l'affectation (l'héritage reprend) et l'effacement explicite (REQ-003-13, qui
  bloque l'héritage). `null` vaut retrait ; l'effacement s'écrit
  `{"properties": {"k": {"clear": true}}}`. Aucun type de propriété n'a de valeur objet,
  la forme est donc sans ambiguïté.

### Lectures datées et cache (REQ-006-5, 6)

- `valid_at`, `as_of` : RFC 3339 avec décalage, analysés strictement ; absents → `now()`
  de la base, renvoyé dans la réponse (`as_of` effectif) pour que le client puisse figer
  ses lectures suivantes.
- **Passé figé (question ouverte H4, tranchée)** : PostgreSQL 18 borne la durée d'une
  transaction (`transaction_timeout`). Le pool de l'instance (`run`), unique et partagé
  par l'API, le service et les tâches de fond, la fixe à `T` pour tout écrivain
  (configuration `[http] write_transaction_timeout_s`, 60 s par défaut ; la plus longue
  écriture mesurée, un changeset de 10⁴ objets, prend 2,5 s, INV-35) ; lectures et
  tâches de fond sont donc bornées aussi. Les commandes ponctuelles (`migrate`,
  `audit purge`) ont leur propre connexion, non bornée. Une transaction commencée à `s`
  est close avant `s + T` ; si `as_of ≤ now() − T − 1 s` (marge d'horloge), aucune
  écriture ne peut plus apparaître à `as_of`. La comparaison se fait avec `now()` de la
  base, lu avant les données (qui sont alors au moins aussi récentes). Le passé figé
  dit que les assertions lues ne changeront plus ; il n'allonge aucun cache (H25,
  ci-dessous).
- **Cache (H25, 006-34a)** : toute lecture, passé figé compris, répond
  `Cache-Control: private, no-cache` (`dated::LIVE`, seule valeur de
  `Moment::cache_control`) avec son ETag. Le corps dépend des droits que l'appelant
  tient maintenant (porte, résumés des liés, lots, espaces du dictionnaire, opérations
  masquées) : le navigateur le stocke pour lui seul (RFC 9111 §5.2.2.7) et ne s'en sert
  qu'après une revalidation réussie (§5.2.2.4), où le serveur rejuge les droits. Une
  route n'atteint `dated::respond` qu'après la porte, le corps de l'appelant construit ;
  l'étiquette couvre les octets servis. Un 304 n'apprend donc rien de plus qu'un 200, et
  un appelant refusé reçoit son refus quelle que soit sa condition (RFC 9110 §13.2.1).
  Le dictionnaire (`/v1/labels`) suit la même règle, `Vary: Accept-Language` en plus.
- **Défaut du transport (H25)** : la couche `transport::cache`, juste sous l'identifiant
  de requête et donc autour de toute couche qui peut répondre, pose `private, no-cache`
  sur toute réponse de `/v1` sans `Cache-Control` (lectures sans étiquette, refus,
  problèmes) ; une réponse qui pose le sien (`no-store`, contrat) le garde. Elle
  n'ajoute pas d'`ETag` : le lot de propriétés n'en a pas (H23). Garde :
  `every_read_of_the_contract_states_its_cache` parcourt les `GET` du contrat.
- **Déconnexion (H25)** : toute réponse à `POST /v1/auth/logout`, refus compris, porte
  `Clear-Site-Data: "cache"` (`dated::CLEAR_CACHE`, posé par `transport::cache` ; Clear
  Site Data §3.1, §4.2.3) : le
  navigateur retire ce qu'il a stocké pour l'origine. Défense en profondeur, honorée en
  HTTPS seulement (§4.2), prise en charge par navigateur non vérifiée ; la garantie reste
  `no-cache`. Le client vide aussi son cache en mémoire (SDK, 006-34b).
- Étiquettes : objet : ETag fort `"<version>.<empreinte>"`, la
  version étant l'identifiant du dernier changeset qui l'a modifié (le même que
  `expected`, REQ-004-11) et l'empreinte les 64 premiers bits (16 chiffres hexadécimaux)
  du SHA-256 des octets du corps (H19) ; liste : ETag faible = empreinte du contenu de la
  page. `If-None-Match` (étiquette entière) → 304 sans corps. Le kit des modules
  (`kit::answer`) calcule l'étiquette composite pour toute lecture d'un objet.
- Rejeté (H25) : `immutable` au passé figé (un droit retiré laissait l'ancien corps
  servi un an, un second utilisateur du même navigateur le recevait du cache) ; une durée
  bornée avec `Vary` sur l'authentification ; `no-store`.

### Curseurs (REQ-006-7, 8)

- Contenu : version, identifiant de la clé du trousseau, `as_of` figé, `valid_at`,
  filtres normalisés, taille de page, dernière clé de tri vue, sens. Sérialisé en JSON
  compact, HMAC-SHA-256 par la sous-clé `Purpose::Cursor`, encodé base64url. Non chiffré :
  il ne contient que ce que le client a envoyé et des clés visibles de lui.
- `as_of` figé = `now()` de la base à la première page. Une transaction commencée avant
  et validée après peut faire apparaître un élément derrière le curseur : c'est le cas
  d'une insertion concurrente ordinaire, sans répétition ni saut d'un élément déjà vu
  (tri par clé). Le gel n'est donc pas borné par `T`, contrairement à `immutable`.
- Une requête avec `cursor` n'accepte que `page_size` ; tout autre paramètre → 400
  (les filtres sont dans le curseur, le lien `next` les contient déjà).
- Signature fausse, clé inconnue ou version inconnue → 400 `invalid-cursor`. Le RBAC est
  le prédicat SQL habituel (ADR 0021), réappliqué à chaque page.
- Tri : clé naturelle puis UUID (préfixes : domaine, valeur ; adresses : domaine,
  valeur ; changesets : temps système décroissant, UUID). Lecture par index (keyset),
  `LIMIT page_size + 1` pour savoir s'il existe une suite.

### Filtres (REQ-006-9, 10)

- **Séparateur des opérateurs (question ouverte H6, tranchée)** : une clé de propriété
  suit `[a-z][a-z0-9_]*.[a-z][a-z0-9_]*` (REQ-003-2) et ne contient jamais `:`. L'opérateur
  suit donc la clé après `:` :
  - `prop.policy.environment=prod` : égal ; répété → un parmi ;
  - `prop.dns.ttl:between=60..3600`, bornes ouvertes `..3600` ou `60..` ;
  - `prop.dns.fqdn:exists=true` ou `false` : présent ou absent.
  Mêmes opérateurs pour les champs du noyau (`usage`, `nature`…) ; `within=<CIDR>`
  désigne l'inclusion. `:` est permis dans une requête (RFC 3986 §3.4, `pchar`).
- **Champs du noyau servis** (021-28) : entités et sites `slug`, `parent` ; domaines
  `slug` ; préfixes `domain`, `value`, `within`, `nature` ; plages `domain`, `first`,
  `within`, `usage` ; adresses `domain`, `value`, `within`, `usage`. Égalité seule
  (répétée : un parmi). `within=<CIDR>` : un préfixe inclus ou égal (`<<=`), une adresse
  dedans, une plage dont les deux bornes y sont ; valeur canonique exigée (bits d'hôte →
  400). `nature`, `usage` : valeurs de leur énumération, sinon 400. Prédicats SQL de la
  liste (`list::objects`, `$12` CIDR, `$13` valeurs), sous le même tri par clé.
- **Déclaration au contrat** (H20, 021/X41) : chaque filtre servi est un `parameter` de
  la liste, typé (`$ref` de l'énumération, `x-kartenn.collection` de la liste d'origine
  des valeurs) ; les filtres de propriétés, en trois gabarits `prop.{key}`,
  `prop.{key}:between`, `prop.{key}:exists` marqués `x-kartenn.template`, sur les seules
  listes qui filtrent par propriété. Test de contrat : chaque liste sondée avec tous les
  noms de filtre du contrat ; un nom accepté (refus autre que « unknown parameter ») doit
  être déclaré.
- Traduction vers le moteur de filtres de la 003 (`kartenn_store_pg::filter`), qui
  garde ses plans et ses budgets ; un paramètre inconnu, une clé non déclarée ou une
  valeur mal typée → 400 avec le nom du paramètre.
- **Filtres de propriétés (arbitrage du 2026-10-19)** : le moteur de la 003 filtre une
  condition dans un domaine, au temps système courant, et pagine par UUID. Un filtre
  `prop.<clé>` exige donc un seul `domain=` ; plusieurs conditions sont intersectées ;
  la liste filtrée est triée par UUID (le curseur porte l'UUID) ; sans domaine, sur les
  entités et les sites, ou à un `as_of` passé → 400 qui le nomme. Les champs du noyau
  (`value`, `first`) restreignent le moteur (`$12`, valeurs de `addressing_object`). Le
  curseur ne fige pas `as_of` : chaque page relit l'état courant (exception de
  REQ-006-7). `within`, `nature`, `usage` s'appliquent ensuite aux objets de la page du
  moteur : une page peut compter moins de `page_size` éléments sans être la dernière
  (021-28). Des sous-requêtes dans
  la liste triée par clé naturelle ne seraient envisagées que si le banc le demande.
- `QUERY` : corps `application/json`
  `{ "valid_at", "as_of", "filters": [{ "field", "op", "value" }], "page_size" }` ; mêmes
  conditions, même traduction. `Accept-Query: "application/json"` sur les collections ;
  réponse avec `Content-Location` absent (pas de ressource de résultat stockée, D9).
  Cache : `private` comme `GET` ; ETag faible de la page ; conditionnelles comme `GET`.
- Une URL de plus de 8 Kio → 414 avant le routage.

### Écritures (REQ-006-11 à 15)

- **Routes par ressource** : `POST /v1/prefixes` → `Operation::CreatePrefix` ;
  `PATCH /v1/prefixes/{id}` → `Operation::Modify…` avec les champs du Merge Patch et
  `expected` = ETag ; `DELETE` → `Operation::Close…` (corps facultatif : `motive`,
  `valid_from`). Le motif d'un `DELETE` sans corps manque → 422 `motive-required`.
- **Routes par ressource (arbitrage du 2026-10-19, 006-16)** :
  - corps de `POST` : les membres du DTO, plus les membres réservés ; `domain` et
    `parent` sont des références `{"id": …}` (la forme du résumé, sans `href`).
    `domains` `{slug}`, `entities` et `sites` `{slug, parent}`, `prefixes` `{domain,
    value, nature, point_to_point, anycast}`, `ranges` `{domain, first, last, usage}`,
    `addresses` `{domain, value, usage}`. Un membre inconnu → 400. 201 et `Location`
    vers l'objet créé, retrouvé par son changeset (la ligne, courante ou historique,
    écrite par lui). `Idempotency-Key` y est accepté comme sur `POST /v1/changesets`
    (REQ-006-15) ; le rejeu rend la même réponse, `Location` compris ;
  - `PATCH` : un seul changeset de N opérations, dans l'ordre : une garde
    `Operation::Expect {kind, id, expected}` (valeur de `If-Match`), puis les champs
    (`slug` → `Rename` ; `parent` → `MoveEntity`/`MoveSite`, `null` = racine ; `domain`,
    `value`, `nature`, `point_to_point`, `anycast`, `usage` → `Update…`, l'`usage`
    courant complété par la route quand il manque), puis les propriétés dans l'ordre des
    clés : valeur (scalaire ou tableau) → `AssignProperty`, `null` → `UnassignProperty`,
    `{"clear": true}` → `ClearProperty`. Seule la garde porte `expected`. Un membre que
    le service ne modifie pas (`id`, `public`, `value` d'une adresse, `first`/`last`
    d'une plage) ou une propriété non déclarée → 422 `invalid-member` et `pointer` vers
    le membre ;
  - `DELETE` : `Close {expected, cascade: false}` ; corps facultatif `{motive,
    valid_from}` ;
  - réponses : 201 (création), 200 (modification, clôture) avec le corps de
    `POST /v1/changesets` (`{changeset, state, warnings, diff, cascaded}`), 202 en
    attente ; `Link` vers le changeset. Un refus dont une violation est
    `changeset.operation.conflict` → 412 (`violations` et `changeset` en extensions),
    sinon 422 ; `operation` est omis, `pointer` désigne le membre source (`/slug`,
    `/parent`, `/properties/<clé>`), `""` (le corps entier) pour la garde, une
    création, une clôture ou un `Update…`, `null` pour une règle de l'état final ;
  - `If-Match` : une seule étiquette forte dont l'opaque est `<UUID>.<16 hex>` ou un
    UUID nu ; seule la version (l'UUID) est comparée (H19) ; absent ou `*` → 428,
    plusieurs valeurs ou syntaxe invalide → 400, étiquette faible ou opaque d'une autre
    forme → 412 (ne peut égaler aucune version).
- **Version d'un objet (arbitrage du 2026-10-19, 006-16)** : la version est le dernier
  changeset qui a écrit l'objet **ou ses propriétés**. Migration 0037 `object_version
  (object_id PK, changeset_id)`, mise à jour dans la transaction du changeset par toute
  écriture de l'objet (création, modification, déplacement, renommage, clôture,
  restauration, cascade) ou de ses affectations (affectation, effacement, retrait),
  initialisée depuis les lignes courantes. Elle donne l'ETag de toute lecture sans
  `as_of` (une lecture à un `as_of` passé garde le changeset de la ligne, pour le 304),
  et `conflict()` (REQ-004-11) lui compare `expected` pour toutes les opérations,
  `POST /v1/changesets` compris. Elle ignore la période visée : une écriture d'une autre
  période la relève aussi (412 superflu possible, perte jamais). La garde `Expect` exige
  `core.<kind>.read` sur l'objet et n'écrit rien.
- **Réponses** : 201 et `Location` vers l'objet (création), 200 (modification ou
  clôture), 202 (en attente) ; toujours
  `Link: </v1/changesets/{id}>; rel="urn:kartenn:rel:changeset"` (type de relation
  d'extension : URI propre à kartenn, RFC 8288 §2.1.2) et `changeset` dans le corps.
- **`If-Match`** : absent sur `PATCH`, `DELETE` ou une action de changeset → 428 ; la
  version qu'elle porte (H19) devient `expected` ; un conflit du pipeline (`expected`
  périmé) → 412.
  `If-Match: *` est refusé (428) : il ne protège de rien.
- **Idempotence** : en-tête `Idempotency-Key` (1 à 255 caractères imprimables) →
  `ChangesetRequest.idempotency_key`.
  - En cours (H8, 409) : `pg_try_advisory_xact_lock` sur l'empreinte (identité, clé) au
    début de la transaction de soumission ; verrou pris par une autre → 409
    `idempotency-in-progress`. Sans lui, la seconde soumission attendrait l'index
    unique puis rejouerait : correct, mais contraire à REQ-006-15.
  - Rejeu : `Outcome::Replayed` donne le changeset ; la route reconstruit la réponse du
    journal du changeset (même statut, même corps). La réponse est fonction du journal,
    lui-même immuable : « inchangée » sans stocker de réponse. Arbitrage du 2026-10-19
    (006-15) : le journal garde aussi les fermetures ajoutées par cascade
    (`changeset.cascaded`, `[{kind, id}]` dans l'ordre de l'expansion ; servies en résumés,
    arbitrage du 2026-11-16, 006-33g1 : `{id, kind, slug, label, href}` pour un objet que
    l'appelant lit, la clé lue à l'instant qui précède le début de la période du
    changeset, `{id}` seul sinon, sans le genre ; la simulation lit les clés au moment de
    la requête, rien n'étant fermé ; la lisibilité suit les droits du moment de la
    réponse, chaque objet situé là où il était à l'instant lu, le rejeu peut donc
    différer de la première réponse par ces seuls résumés, REQ-006-15), et le 422 sert
    les erreurs puis les avertissements, dans l'ordre des colonnes `violations` et
    `anomalies` du journal. Statut rejoué : 202 pour un changeset d'approbation ou de
    proposition (même décidé depuis), sinon 201 (`applied`) ou 422 (`refused`) ; seul
    l'`instance` d'un problème, propre à chaque requête, diffère.
  - Contenu différent : `RequestError::IdempotencyConflict` → 422.
  - Purge des clés expirées : tâche de fond (REQ-006-38).
- **`POST /v1/changesets` (arbitrage du 2026-10-19, 006-14)** :
  - corps `application/json` (autre type → 415), ni JSON Patch ni Merge Patch :
    `{motive, valid_from, valid_to, operations}`. `valid_from` et `valid_to` sont des
    dates RFC 3339 avec décalage ; `valid_to` absent ou `null` vaut l'infini (pas de
    valeur spéciale), `valid_from` absent vaut l'heure de la base (REQ-004-3) ; les
    deux absents : `[instant de la transaction, ∞)`. Les opérations gardent la forme du
    service (discriminant `op`, `Ref` `{"id": …}` ou `{"local": n}`, période de
    `within` en microsecondes) jusqu'au DTO du contrat (006-22) ;
  - `?simulate=true` → 200 `{valid, violations, diff, sample, cascaded, sections,
    placements, placements_truncated}` (`placements` :
    `[{object, kind, before, after, operation}]`, parent avant et après, au présent, de
    chaque objet dont le parent change, déduit ou déclaré ; un objet créé part de
    `before: null`, un objet fermé quitte l'arbre et n'y figure pas ; `operation` : indice
    de la première opération qui écrit l'objet, numéroté comme celui des violations (une
    opération sous `within` porte celui de son enveloppe, une opération de module le
    sien), `null` pour un objet qu'aucune opération n'écrit, placé par effet, A26 ;
    d'abord les objets des opérations, dans leur ordre, puis ceux qu'elles
    déplacent, dans l'ordre des adresses ; sous le filtre de lecture de l'arbre : un objet
    que l'appelant ne lit pas n'y figure pas, un parent qu'il ne lit pas vaut `null` ; au
    plus 1000, et pas plus de 1000 objets lisibles examinés hors des opérations : au-delà,
    `placements_truncated: true`, compté sur le lisible ; `before` et `after` toujours
    présents ; *amendé par la 021*, A12, A26, tâches 021-24a et 24c), rien de
    journalisé, donc sans lien ; appliqué → 201, `Location` et `Link` vers le
    changeset ; en attente → 202 et `Link` ; corps `{changeset: {id, href}, state, …}` ;
  - indice d'opération : la violation du noyau porte `operation: Option<usize>`,
    renseigné par le pipeline là où une opération en est la source (planification,
    écriture, cascade : l'opération de la clôture) et journalisé avec elle ; une
    violation de l'état final (REQ-004-7) n'en a pas : `operation` et `pointer` valent
    `null`. Le pointeur désigne l'opération entière (`/operations/2`), pas un membre.

### Erreurs (REQ-006-20 à 23)

- `type` : URN stable `urn:kartenn:problem:<slug>` (RFC 9457 §3.1.1 demande une
  référence d'URI, pas une URL résoluble) ; une URL demanderait un nom de domaine réel
  et stable. Chaque slug est documenté dans le contrat OpenAPI.
- Correspondance des erreurs du service :

| Erreur | Statut | `type` |
|---|---|---|
| JSON invalide, paramètre inconnu, date sans décalage, curseur invalide | 400 | `bad-request`, `invalid-cursor` |
| Sans authentification, jeton invalide | 401 | `unauthenticated` |
| Droit manquant pour une action hors changeset sur un objet visible (lecture d'administration, action sur un changeset, filtre de sortie), CSRF | 403 | `forbidden`, `cross-site-request` |
| Objet absent ou invisible | 404 | `not-found` |
| Objet visible mais clos, dont la route ne sert pas un objet clos (journal d'un cluster ou d'un workload clos, spec 019, Q-019-28) | 410 | `gone` |
| Annulation en conflit, état d'un changeset incompatible, idempotence en cours, morceau différent | 409 | `conflict`, `undo-conflict`, `idempotency-in-progress` |
| ETag périmé | 412 | `precondition-failed` |
| Corps trop gros | 413 | `payload-too-large` |
| URL trop longue | 414 | — (avant le routage, corps minimal) |
| Type de média | 415 | `unsupported-media-type` |
| Changeset refusé (`Outcome::Refused`), droit d'écriture manquant (règle `core.object.forbidden`, REQ-005-22), motif manquant, trop d'opérations, clé d'idempotence réutilisée, membre non modifiable ou propriété non déclarée, filtre de sortie ou durée invalide | 422 | `changeset-refused`, `motive-required`, `too-many-operations`, `idempotency-key-reused`, `invalid-member`, `invalid-override` ; `invalid-import` ne sort plus en réponse, il décrit l'`error` d'un import (H18) |
| Lot écrit hors changeset refusé en entier : lignes invalides, plafond du lot dépassé (spec 019, Q-019-21) | 422 | `invalid-batch` (extensions `code`, le code du module, et `violations` `BatchViolation`) |
| `If-Match` absent | 428 | `precondition-required` |
| Quota | 429 | `rate-limited` |
| Délestage, délai, journal d'audit indisponible (`RequestError::Audit`), base indisponible | 503 | `unavailable` |
| Panique, erreur inattendue | 500 | `internal` |

- `violations[]` : `{ rule, severity, detail, subjects[], operation, pointer }`, où
  `pointer` est un JSON Pointer (RFC 6901) dans le corps de la requête
  (`/operations/2/value`) ; pour une route par ressource, l'indice est omis.
- `invalid-batch` : `violations[]` de schéma `BatchViolation`, `{ pointer, detail }`, le
  pointeur vers la ligne du corps (`/opened/3`) ou `""` pour le corps entier ; schéma
  de la réponse `InvalidBatchProblem` (spec 019, Q-019-21).
- Le droit d'écriture d'un objet est une règle du catalogue (REQ-005-22) : son absence
  est une violation du changeset, listée avec les autres dans la même réponse 422
  (REQ-006-21), et peut faire du changeset une proposition ; 403 reste aux actions que
  ne porte pas un changeset (arbitrage de la tâche 006-23).
- Un 404 pour un objet invisible est produit par le prédicat de lecture (ADR 0021) : la
  requête ne distingue pas « absent » d'« invisible », il n'y a rien à masquer après coup.
- Les détails ne contiennent que des identifiants et des messages de règles ; une
  valeur de propriété sensible (REQ-005-21) n'y figure jamais.

### Authentification et sessions (REQ-006-24 à 28)

- **Couche d'authentification** : `Authorization: Bearer` → `kartenn_auth::tokens` ;
  `Basic` → `authn::authenticate_service` ; sinon cookie `__Host-kartenn-N` →
  `Session::open`, `StateCache::check`. Deux preuves à la fois (cookie et
  `Authorization`) → 400 : pas de priorité implicite.
- **Identité juste-à-temps des jetons** : `authn::seen`, variante de `logged_in` sans
  événement ; `logged_in` reste pour la connexion OIDC.
- **Cookies** : un module `cookies` construit les `Set-Cookie` (`__Host-`, `Secure`,
  `HttpOnly`, `SameSite=Strict`, `Path=/`, pas de `Domain`) ; la session est réémise si
  sa dernière activité date de plus d'une minute ; suppression par `Max-Age=0`. Une
  requête qui porte `Kartenn-Background: ?1` n'est pas une activité (`NotActivity`) :
  ni `seen` prolongé ni cookie réémis (*amendé par la 021*, A14), sauf après un
  rafraîchissement des groupes : cookie réémis, `seen` inchangé (*amendé par la 021*,
  A15).
- **Secours** : `POST /v1/auth/breakglass` (`name`, `passphrase`, `code`) →
  `authn::authenticate_breakglass` ; session marquée « secours », absolue 1 h.
- **TLS** : `Transport { client, tls }` calculé en couche 4 ; sans TLS, Basic → 401 et
  aucun `Set-Cookie` (la couche des cookies vérifie `tls` avant d'émettre).
- **CSRF** : couche 8, sur `POST`, `PUT`, `PATCH`, `DELETE` authentifiés par cookie.
  `QUERY`, `GET`, `HEAD`, `OPTIONS` exemptés. Pas de CORS : l'API ne répond à aucun
  pré-vol (`OPTIONS` → 405 hors routes), le BFF est de même origine.

### Débit et délestage (REQ-006-29, 30)

- `governor` : un limiteur à clé par compartiment (lecture, écriture, anonyme), clé =
  UUID d'identité ou adresse IP (IPv6 regroupée par /64). Poids : 1 par requête ; un
  morceau d'import pèse `⌈éléments / 1 000⌉`. Mémoire : purge des clés inactives par
  minuterie locale (`retain_recent`).
- 429 : `Retry-After` = attente avant le prochain jeton, arrondie à la seconde
  supérieure ; `RateLimit-Policy: "w";q=20;w=1` et `RateLimit: "w";r=0;t=<s>` (draft-11,
  noms de politique `r`, `w`, `a`). Événement d'audit d'abus agrégé (REQ-012-19).
- Délestage : `LoadShedLayer` puis `ConcurrencyLimitLayer` → 503 `Retry-After: 1`.
  Plafond par défaut : 2 × la taille du pool. Pas de file d'attente dans kartenn : la
  file est celle du noyau (connexions acceptées non encore lues) ; une requête qui
  attendrait serait de toute façon hors budget.

### Transport (REQ-006-31, 32)

- Écoute : `hyper-util` (HTTP/1.1 et HTTP/2) ; en TLS, `tokio-rustls` avec ALPN `h2`,
  `http/1.1` ; sans TLS, `h2c` par connaissance préalable (derrière un proxy).
- Certificats : `[http.tls] cert_file`, `key_file`, relus sur `SIGHUP` (rotation sans
  arrêt) ; TLS 1.2 et 1.3 seulement (défauts de rustls).
- Compression : `CompressionLayer` (`zstd`, `br`, `gzip`), prédicat
  `SizeAbove::new(1024)` et un prédicat propre : absence de l'extension de réponse
  `Secret` posée par les routes qui montrent un secret (création de compte de service,
  ajout de secret). Une réponse de taille inconnue est compressée (comportement de
  `SizeAbove`), sans effet : nos réponses ont une taille connue.
- Limite de corps : `RequestBodyLimitLayer` (16 Mio par défaut ; 413 sur
  `Content-Length` annoncé ou en cours de lecture) ; morceaux d'import : 10 000 éléments
  vérifiés après lecture (413).

### Versions et contrat (REQ-006-33 à 35)

- Routeur `/v1` construit par features : chaque module ajoute ses routes et ses schémas
  (`OpenApiRouter` d'utoipa-axum). `GET /v1/openapi.json` sert le document de la build.
- **Cache du contrat (amendement 023/A5, tâche 023-4)** : `openapi::Served` sérialise le
  document une fois au démarrage, en JSON compact aux membres triés (passage par
  `serde_json::Value` : les extensions d'utoipa sont des tables de hachage, dont l'ordre
  varie d'un processus à l'autre), et calcule son ETag fort, le SHA-256 complet des
  octets en hexadécimal. Réponse `Cache-Control: no-cache` ; `If-None-Match` (comparaison
  faible, RFC 9110 §13.1.2) qui le nomme → 304 sans corps. Deux instances de la même
  build servent donc le même ETag ; la bibliothèque cliente en fait une part de la
  révision de son catalogue (023/REQ-023-2).
- **Extension `x-kartenn` (amendement 023/A5, tâche 023-5)** : ce que les clients
  découverts (ADR 0035) ne tirent pas des conventions. Le kit la produit, donc tout module
  la reçoit :
  - `kit::presented(router, "/<coll>", key, columns)` sur le `PathItem` de collection :
    `{"key": [...], "columns": [...]}`. `key` liste les **filtres** de la liste dont
    l'égalité désigne un seul objet à une date (la clé naturelle), dans l'ordre d'une
    référence `<domaine>/<valeur>` ; vide quand l'objet n'en a pas (machine, flux, valeur
    d'axe). Le kit refuse au démarrage une clé qui n'est pas un filtre. `columns` : les
    membres d'une table par défaut ;
  - `kit::commanded(router, path, méthode, nom)` sur une opération : `{"command": nom}`,
    le verbe des clients (`GET /v1/verdicts` → `check`, `POST /v1/policy-reports` →
    `report`).
  Portent la clé et les colonnes les collections paginées du noyau (dont `anomalies`), de
  `vlan`, `machines`, `policy` et `flow`. Le comparateur ne lit que les opérations :
  l'extension est un ajout, et son retrait ne casse rien non plus (elle est facultative
  pour les clients).
- Contrat de référence : `specs/006-api-rest/openapi-v1.json`, régénéré par
  `cargo run -p kartenn-server --all-features -- openapi` (depuis la 008). Test : le document produit
  est comparé au fichier par un comparateur interne (chemins, opérations, paramètres
  requis, schémas : un retrait, un champ requis ajouté en entrée, un type changé →
  échec) ; un ajout demande de régénérer le fichier.
- `QUERY` dans OpenAPI : OpenAPI 3.2 a un champ `query` dans `PathItem`, que utoipa 6
  sait produire, mais la macro `#[utoipa::path]` ne connaît pas `QUERY` et le champ est
  invalide dans un document 3.1. Le contrat reste en 3.1 (H12, générateurs de SDK) ;
  l'opération `QUERY` est construite à la main et placée dans l'extension `x-query` du
  `PathItem`. Passer en 3.2 quand les générateurs suivront : changement additif.
- Capacités : modules, versions, déclarations de propriétés, plugins UI, et les limites
  (page, changeset, morceau, corps, rétention d'idempotence).
- **Schémas du contrat (arbitrage du 2026-10-19, 006-22)** :
  - les opérations d'un changeset (corps de `POST /v1/changesets` et des morceaux
    d'import) sont lues par un DTO miroir de `kartenn-rest` (`OperationDto`, 35
    variantes, `From` exhaustif vers le service) : le DTO est le contrat, le service
    reste libre d'évoluer ; un test lit un exemple de chaque variante par les deux types ;
  - toute réponse est une structure typée `Serialize` + `ToSchema` servie telle quelle
    (plus de `json!`) : le schéma est celui qui sert ;
  - les énumérations du noyau (nature, usages, genre d'objet) ont un miroir de schéma
    dans `kartenn-rest`, lié par un `match` exhaustif et un test de sérialisation ;
  - les routes servies par un même handler pour les six collections (objets, valeurs de
    propriétés) sont documentées à la main, opération par opération ; `QUERY` reprend
    les réponses du `GET` voisin.

### Imports et tâches de fond (REQ-006-17 à 19, 38)

- Migration : `import_chunk (import_id, n, digest, elements jsonb)` ; `import.state`
  gagne `uploading`. `start` lit les morceaux dans l'ordre, appelle `create_import` (tri,
  lots) dans une transaction, passe l'import à `ready`. **Amendé par H18** : ce travail
  passe dans la tâche `import:<id>` (état `sorting`), voir plus bas.
- Table `job (name, due_at, period, lease_until, holder, heartbeat_at)` ; une ligne par
  tâche périodique, plus une par import prêt (`import:<id>`). Boucle de chaque instance
  (toutes les 5 s) : `SELECT … WHERE due_at <= now() AND (lease_until IS NULL OR
  lease_until < now()) FOR UPDATE SKIP LOCKED LIMIT 1`, prise du bail (30 s), battement
  toutes les 10 s pendant l'exécution, puis `due_at = now() + period` et bail libéré.
- Tâches : `import` (`run_import`, un lot par battement au plus), `expire-pending`
  (`review::expire_pending`, 1 min), `reevaluate-expected` (`expected::reevaluate_outdated`,
  5 min), `public-drift` (`registry::public_drift` puis changeset système, au démarrage
  de la version et chaque jour), `idempotency-purge` (1 h).
- Minuteries locales : purge de `StateCache`, du `FailureLimiter` et des limiteurs,
  rechargement des JWKS et de la découverte (5 min).
- **Imports (arbitrage du 2026-10-19, 006-21)** :
  - états : `uploading`, `sorting` (H18), `ready` (renomme `queued` de la 004),
    `running`, `paused`, `done`, `cancelled` ; les lots gardent `queued`, `applied`, `failed` ;
  - droits : créer est ouvert à tout appelant authentifié ; déposer, démarrer,
    reprendre, annuler et lire sont réservés à l'auteur (un autre appelant → 404, comme
    un objet invisible). Aucune permission nouvelle : chaque lot est un changeset de
    l'auteur, soumis à ses droits lot par lot. Ses droits comptent ses groupes : la
    tâche de fond n'a pas son jeton, donc `start` et `resume` gardent dans l'import un
    instantané de son émetteur et de ses groupes (colonne `import.author_subject`,
    migration 0059), comme un changeset en attente garde celui de son auteur (005,
    REQ-005-22) ; chaque lot est soumis avec lui (correctif du 2026-10-23 : sans lui,
    une personne dont les droits viennent d'un groupe voyait ses lots refusés par
    `core.object.forbidden`) ;
  - `POST /v1/imports {source}` → 201, `Location`, corps = représentation ;
  - `PUT /v1/imports/{id}/chunks/{n} {elements: [{external_id, operation}]}` (`n ≥ 0`,
    trous admis, morceaux lus par `n` croissant au démarrage ; opérations sous la forme
    du service, comme `POST /v1/changesets`) : nouveau → 201, renvoi identique (même
    empreinte SHA-256 du tableau `elements` sérialisé) → 200 sans effet, contenu
    différent → 409 `conflict`, plus de 10 000 éléments → 413 `payload-too-large`,
    import hors `uploading` → 409 ; le morceau pèse `⌈éléments / 1 000⌉` au quota ;
  - `POST …/start` → 202 et `Location` vers l'import (`uploading` → `sorting`, sinon
    409), efface l'`error` précédente et pose la tâche `import:<id>` (H18) ; la tâche
    lit les morceaux par `n` croissant, appelle `create_import` (tri, lots) dans une
    transaction et passe à `ready`. Une erreur de tri (`ImportError` : identifiant
    externe manquant, référence locale inconnue, cycle) ramène l'import à `uploading`
    et enregistre `error` (colonne `jsonb`, problème `invalid-import` et ses
    violations) ; aucun lot n'est créé. Le tri tient sous le bail grâce au battement ;
    une instance arrêtée pendant le tri laisse l'import en `sorting`, repris par la
    suivante ;
  - `POST …/resume` → 202 (`paused` → `ready`, sinon 409) ; `POST …/cancel` → 200
    (`uploading`, `sorting`, `ready`, `running`, `paused` → `cancelled`, sinon 409) : le lot en
    cours se termine, les lots appliqués restent. Aucune action n'exige `If-Match` :
    l'état fait garde ;
  - `GET /v1/imports/{id}` → `{id, source, state, chunks, elements, batches: {applied,
    remaining}, report, error, links: {self}}` (`error` absent sauf après un tri
    échoué, H18) ; `Retry-After: 5` en `sorting`, `ready` et `running` ;
  - exécution : `start` et `resume` posent la tâche `import:<id>` (due aussitôt) ; une
    exécution applique les lots restants l'un après l'autre sous le bail, relit l'état
    avant chaque lot (arrêt sur `cancelled`), et retire la tâche quand l'import est
    `done`, `paused` ou `cancelled`. Une instance arrêtée laisse le lot en cours annulé
    (transaction) ; la suivante reprend au premier lot non appliqué.

### Sondes et corrélation (REQ-006-36, 37)

- `live` : 200 si la boucle tourne. `ready` : `SELECT` de la version des migrations,
  état des sorties d'audit (`SinkHealth`) ; 503 sinon, corps sans détail.
- `Request-Id` en réponse et `instance` dans le problème ; `RequestContext { actor,
  source, request_id, trace }` rempli par les couches 1, 4 et 6.

### Configuration

```toml
[http]
listen = "0.0.0.0:8443"
public_origin = "https://kartenn.example"   # CSRF, liens absolus, redirect_uri par défaut
trusted_proxies = ["10.0.0.0/8"]
max_body_bytes = 16777216
request_timeout_ms = 30000
write_transaction_timeout_s = 60
max_in_flight = 0            # 0 = 2 × la taille du pool

[http.tls]                  # absent = HTTP clair derrière un proxy
cert_file = "/etc/kartenn/tls.crt"
key_file = "/etc/kartenn/tls.key"

[http.rate]
read = { per_second = 50, burst = 200 }
write = { per_second = 10, burst = 20 }
anonymous = { per_second = 20, burst = 20 }
```

`kartenn.example` est un domaine réservé (RFC 2606). Sans `[http]`, l'instance ne sert
pas l'API (tâches de fond seules), utile à un job dédié.

## Erreurs et cas limites

| Cas | Comportement | REQ |
|---|---|---|
| Deux preuves d'authentification | 400 | 26 |
| `If-Match: *` | 428 | 14 |
| Curseur d'une clé retirée du trousseau | 400 ; le client recommence | 8 |
| `as_of` dans le futur | 400 (le temps système n'a pas d'avenir) | 5 |
| Import `start` deux fois | 409 (état `ready` ou au-delà) | 17 |
| Tri d'un import impossible | `start` → 202 ; la tâche ramène l'import à `uploading` avec `error` (`invalid-import`) (H18) | 17 |
| Instance arrêtée pendant un lot | lot atomique, rejoué par une autre instance | 18 |
| `QUERY` vers une route sans `QUERY` | 405 et `Allow` | 10 |
| Journal d'audit indisponible pendant une lecture | 503 (échec fermé, REQ-012-11) | 20 |
| Horloge de l'instance décalée | sans effet : `now()` de la base fait foi | 6 |

## Alternatives considérées

- Réponse rejouée stockée en base (`idempotency_key.response`) : reconstruction depuis
  le journal suffisante et sans stockage.
- Attendre l'index unique pour une clé d'idempotence en cours : rejet, contredit le 409
  de REQ-006-15.
- Curseur chiffré : rien de secret dedans ; la signature suffit.
- `type` des problèmes en URL HTTP : demande un nom de domaine réel ; l'URN est stable.
- CORS ouvert : aucun client navigateur hors BFF prévu.

## Risques

- **`QUERY` mal relayé** par un proxy ancien (méthode inconnue → 405 ou 501 du proxy) :
  `GET` reste disponible pour tout filtre sous 8 Kio ; documenté dans le guide
  d'exploitation.
- **Limites par instance** : plafond réel N × la limite ; documenté (H11).
- **`transaction_timeout`** coupe une écriture anormalement longue : c'est voulu, mais
  un import mal dimensionné échouera ; lots ≤ 10 000 opérations (2,5 s mesurées).
- **Contrat** : un comparateur interne peut laisser passer un cas cassant rare ; il
  couvre les cas listés, complété par la revue.

## Stratégie de test

| REQ | Tests |
|---|---|
| 1 à 4, 33 à 35 | Contrat : opérations présentes, comparateur sur le fichier de référence |
| 5 à 10 | Intégration `tower` : formats de date, cache (`immutable`, 304), pagination sous écritures concurrentes, curseur altéré, filtres et `QUERY` équivalents, 414 |
| 11 à 16 | Intégration : réponses 201, 200, 202, 422 et `violations`, 428, 412, idempotence (rejeu, contenu différent, en cours par deux requêtes simultanées), actions sur changeset |
| 17 à 19, 38 | Intégration à plusieurs planificateurs sur la même base : un seul exécutant, reprise après arrêt simulé |
| 20 à 23 | Un test par ligne du tableau des erreurs ; 404 identique pour invisible et absent |
| 24 à 28 | Matrices : CSRF, TLS et `Forwarded`, cookies (attributs, réémission), Bearer et Basic ; flux OIDC contre un émetteur de test |
| 29 à 32 | Quotas et délestage sous charge ; compression et exception « secret » ; HTTP/2 et ALPN sur vrai TCP + TLS |
| 36, 37 | Sondes base arrêtée ; `Request-Id` identique dans réponse, log et audit |
| 39 | Banc `bench-http` : scénarios de `bench-core` à travers HTTP, et charge (200 utilisateurs, 50 écritures/s) |

## ADR

- ADR 0022 (accepté le 2026-10-19) : contrat HTTP de l'API : `/v1`, curseurs signés, `QUERY`, Merge
  Patch, `If-Match` obligatoire, URN de problèmes.
- ADR 0023 (accepté le 2026-10-19) : tâches de fond sous bail dans PostgreSQL (H9, H16).
