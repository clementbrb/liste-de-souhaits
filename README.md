# Ma liste de souhaits

Une petite application familiale pour préparer Noël : chaque **membre** tient une **liste de souhaits**, les autres membres indiquent de quels cadeaux ils s'occupent pour éviter les doublons. Un membre peut aussi discuter anonymement avec le propriétaire d'un souhait. La connexion se fait sans mot de passe, via un **lien magique** envoyé par e-mail.

## Stack

- **Backend** : Rust avec [Laravel for Rust](https://laravel.com/rust/docs/) (routing, validation, ORM, files d'attente).
- **Frontend** : [Inertia v3](https://inertiajs.com/) + **Svelte 5** + TypeScript, stylé avec **Tailwind CSS 4** et **DaisyUI 5**.
- **Base de données** : PostgreSQL (sessions, cache et jobs sont aussi stockés en base par défaut).
- **Build** : Vite (via `vite-plus`).

## Contribuer

### Prérequis techniques

- [Rust](https://www.rust-lang.org/tools/install) (toolchain `cargo`)
- [Node.js](https://nodejs.org/) `^22.18 || ^24.11 || >=26` et `npm`
- Une instance **PostgreSQL** accessible (par défaut `postgres://postgres@127.0.0.1/laravel`)

Redis est optionnel : par défaut, le cache, les sessions et la file d'attente utilisent la base de données.

### Lancer le projet en local

```bash
cp .env.example .env
# renseigner DATABASE_URL si besoin, puis :
cargo run -- key:generate
cargo run -- migrate        # crée le schéma (la base "laravel" doit exister)
npm install
npm run dev                  # serveur Rust + worker de jobs + Vite, en parallèle
```

L'application est ensuite disponible sur [http://localhost:8000](http://localhost:8000).

La CLI `laravel` peut remplacer `cargo run --` si elle est installée (ex. `laravel migrate`).

### Vérifications usuelles

```bash
cargo test                   # tests fonctionnels Rust
npm run types:check          # typecheck du frontend (svelte-check)
npm run check                # lint/format du frontend
npm run build                # build de production des assets
```

## Licence

Logiciel open-source sous licence [MIT](LICENSE.md).
