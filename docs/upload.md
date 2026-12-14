# Upload de fichiers : à décider

Document de préparation de réunion. L'upload n'est pas encore implémenté : ce fichier
décrit ce qu'il faut savoir et liste les choix à faire en équipe.

## 1. État actuel

- Aucune route d'upload dans le back : seules `health`, `register`, `login`, `logout` et
  `me` existent (`back/src/main.rs`).
- Rien côté front non plus.
- L'extracteur `Multipart` d'axum n'est **pas activé** : c'est une *feature* optionnelle,
  et `back/Cargo.toml` déclare `axum` sans features. L'activer modifie `back/Cargo.lock`
  (fichier protégé, voir `AGENTS.md`).

## 2. Ce qui passe sur le réseau

Il existe deux façons courantes d'envoyer un fichier en HTTP.

### a) `multipart/form-data`

C'est ce qu'envoie un `<form enctype="multipart/form-data">`, ou un `fetch` avec un
`FormData`. Le corps est découpé en **parties** séparées par un `boundary` :

```http
POST /files HTTP/1.1
Content-Type: multipart/form-data; boundary=----XyZ123
Content-Length: 1048923

------XyZ123
Content-Disposition: form-data; name="workspace_id"

42
------XyZ123
Content-Disposition: form-data; name="file"; filename="report.pdf"
Content-Type: application/pdf

%PDF-1.7 ... (octets binaires du fichier) ...
------XyZ123--
```

Chaque partie a :

- un `name` : le nom du champ ;
- pour un fichier, un `filename` et un `Content-Type`, **tous deux choisis par le client** ;
- ses octets bruts, sans base64.

Une seule requête peut donc porter des métadonnées et un ou plusieurs fichiers.

### b) Corps brut (`application/octet-stream`)

```http
PUT /files/report.pdf HTTP/1.1
Content-Type: application/pdf
Content-Length: 1048576

(octets du fichier, rien d'autre)
```

Le corps entier est le fichier. Les métadonnées passent alors par l'URL, des query
params ou des headers.

> Pour voir une vraie requête : devtools du navigateur → onglet **Network** → faire un
> upload sur n'importe quel site → onglet *Payload* / *Request*.

## 3. Ce que reçoit axum

axum ne reçoit pas « un fichier » mais un **flux d'octets** (`Body`), qui arrive par
morceaux depuis la socket. Les extracteurs le mettent en forme :

| Extracteur | Comportement |
| --- | --- |
| `Bytes` / `String` | lit **tout** le corps en mémoire, puis appelle le handler |
| `Multipart` | parse les parties **une par une, en streaming** (`next_field().await`) ; chaque champ peut être lu par chunks |
| `Body` (+ `into_data_stream()`) | flux brut, contrôle total |

**Limite par défaut : 2 Mo.** axum applique un `DefaultBodyLimit` de 2 Mo aux
extracteurs qui lisent le corps. Au-delà, la requête est refusée avec une
`413 Payload Too Large` avant d'arriver au handler. Il faudra relever cette limite
**sur la route d'upload uniquement**, et fixer notre propre plafond.

## 4. Points à garder en tête, quel que soit le choix

- **Streaming plutôt que tout en mémoire.** Avec `Bytes`, un fichier de 2 Go occupe
  2 Go de RAM par requête. En streaming, chaque morceau traverse une chaîne
  *compression → chiffrement → écriture disque* et la mémoire reste constante.
- **Compresser avant de chiffrer.** Une donnée chiffrée ressemble à de l'aléatoire et
  ne se compresse plus du tout.
- **Le `filename` n'est pas fiable.** Il peut valoir `../../etc/passwd`. Ne jamais
  l'utiliser comme chemin sur disque : stocker sous un identifiant (UUID) et garder le
  nom d'origine en base.
- **Le `Content-Type` déclaré n'est pas fiable.** Pour décider du traitement (texte,
  image, audio… pour le résumé IA), détecter le type réel via les *magic bytes*
  (crate `infer`, par exemple).
- **Droits.** Vérifier que l'utilisateur a le droit d'écrire dans le workspace cible
  **avant** de lire tout le corps.

## 5. Décisions à prendre

### 5.1 Format de la requête

| Option | Pour | Contre |
| --- | --- | --- |
| `multipart/form-data` | métadonnées et fichier(s) dans le même appel ; natif avec `FormData` | parsing plus complexe ; feature axum à activer |
| Corps brut (`octet-stream`) | simple ; streaming direct du corps | métadonnées à faire passer ailleurs (URL, headers) ; un fichier par requête |

**Décision :**

### 5.2 Taille maximale d'un fichier

Plafond à fixer (et éventuellement un quota par utilisateur ou par workspace).

**Décision :**

### 5.3 Upload simple ou par morceaux (reprenable)

| Option | Pour | Contre |
| --- | --- | --- |
| Une seule requête | simple à écrire et à tester | une coupure réseau à 90 % oblige à tout recommencer |
| Par morceaux (protocole *tus*, ou plusieurs `PATCH` avec un offset) | reprise possible ; adapté aux grosses vidéos | plus complexe : état côté serveur, assemblage, nettoyage des uploads abandonnés |

**Décision :**

### 5.4 Description dans l'OpenAPI

Avec utoipa, un upload se documente via
`request_body(content_type = "multipart/form-data", ...)` (ou `application/octet-stream`).
Cela change les types générés dans `front/src/openapi_schema.d.ts`. Lié au choix du
style d'API, encore ouvert (voir `AGENTS.md`).

**Décision :**

### 5.5 Stockage

- Où vont les fichiers : disque local (volume Docker), stockage objet… ?
- Quel algorithme de compression (ex. `zstd`) et de chiffrement (AEAD par blocs) ?
- Où et comment est gérée la clé de chiffrement ?

**Décision :**
