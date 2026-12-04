# Commande terminal `claude-launcher` : plan

Objectif : lancer Claude Code (CLI) avec un profil du launcher sans quitter le
terminal, depuis n'importe quel dossier.

```
claude-launcher                      interface interactive (TUI)
claude-launcher start <profil> [-- <args claude>]
claude-launcher list [--json]
claude-launcher path install|uninstall|status
claude-launcher --help | --version
claude-launcher [--theme <nom>] [--bars <nom>]   (une exécution)
```

## 1. Choix d'architecture

### Binaire séparé dans le crate (retenu)

`src-tauri/src/bin/claude-launcher.rs`, à côté du binaire de l'app.

Pourquoi pas un mode CLI du même exe :

- En release, l'exe de l'app est compilé avec `windows_subsystem = "windows"`.
  Un exe GUI lancé depuis PowerShell n'a pas de console : stdout/stdin ne sont
  pas reliés au terminal et PowerShell n'attend pas sa fin (code de sortie
  perdu). `AttachConsole` ne règle qu'une partie du problème (le prompt revient
  immédiatement et se mélange à la sortie). Un binaire console dédié se
  comporte comme n'importe quelle commande.
- Le binaire séparé n'enregistre pas `tauri-plugin-single-instance` (il
  n'appelle pas `run()`), donc aucun conflit avec le verrou de l'app : on peut
  utiliser la CLI pendant que l'app tourne, et plusieurs CLI en parallèle.
- Il ne charge ni WebView ni runtime Tauri : démarrage instantané.
- Le CLI de Tauri 2 détecte les binaires de `src/bin` et les embarque dans les
  bundles (NSIS : copiés dans `$INSTDIR` ; macOS : `Contents/MacOS` ; deb/rpm :
  `/usr/bin`). Il faut `default-run` dans `Cargo.toml` pour que `tauri dev` et
  `tauri build` sachent quel est le binaire principal.

Toute la logique vit dans la lib (`src-tauri/src/cli/`), le binaire n'est
qu'un point d'entrée : les tests passent par `cargo test` comme le reste, et
le code est partagé avec l'app (installation dans le PATH).

### Crate TUI : ratatui + crossterm

- ratatui est la référence actuelle en Rust (successeur de tui-rs), rendu
  immédiat, widgets liste/paragraphe suffisants.
- crossterm fonctionne nativement sur la console Windows (Windows Terminal,
  conhost, PowerShell) ainsi que sur macOS/Linux, sans dépendance C.
- ratatui réexporte crossterm (`ratatui::crossterm`) : une seule version.

Parsing des arguments écrit à la main (pas de clap) : la grammaire est petite
et l'aide doit être traduite selon la langue des settings, ce que clap gère
mal.

## 2. Réutilisation de la logique existante

- `ProfileStore::load_default()` : même `profiles.json`, mêmes dossiers.
- Création : `ProfileStore::create_profile` puis `set_profile_env`, avec les
  mêmes validations (nom non vide, couleur `#RRGGBB`, noms de variables). Les
  fonctions de validation deviennent publiques (`validate_name`,
  `validate_hex_color`, `validate_env_vars`) pour valider le formulaire TUI
  avant d'écrire quoi que ce soit, sans dupliquer les règles.
- `launcher.rs` :
  - nouvelle fonction `apply_cli_env(cmd, profile)` : retire les variables
    Claude héritées (`strip_inherited_claude_env`), applique les env vars du
    profil, `CLAUDE_CONFIG_DIR` et le marqueur `CML_PROFILE_ID`. Utilisée par
    `launch_cli` (nouveau terminal, inchangé côté app) et par la nouvelle
    variante.
  - nouvelle fonction `find_claude_cli()` : `claude.exe` puis `claude.cmd`
    dans le PATH sous Windows, `claude` dans le PATH puis les emplacements
    habituels sous macOS/Linux.
  - nouvelle fonction `run_cli_in_terminal(profile, cwd, args) -> code` :
    lance `claude` dans le terminal courant. Sous Unix, `exec` remplace le
    process (stdio, signaux et code de sortie sont ceux de claude). Sous
    Windows, spawn avec stdio hérité, attente, puis code de sortie propagé ;
    un handler console ignore Ctrl+C dans le parent pour qu'il reste vivant
    tant que claude tourne (le handler n'est pas hérité par claude).
- `sync_target_profile_if_configured` est appelé avant chaque lancement, comme
  dans l'app ; `record_cli_dir` mémorise le dossier dans les récents du profil.
- Statut et usage : `ProcessTracker::apply_statuses` (scan des process, comptes,
  usage lu dans le fichier de Claude Desktop). Si l'usage live est activé dans
  les settings, la TUI le rafraîchit en arrière-plan via
  `usage::fetch_live_usage` (même token, même endpoint que l'app).

### Cohérence avec l'app ouverte

L'app garde `profiles.json` en mémoire : un profil créé par la CLI serait
écrasé à la prochaine sauvegarde de l'app. `ProfileStore` mémorise donc la
date de modification et la taille du fichier, et `reload_if_changed()` relit
le fichier s'il a changé. L'app l'appelle avant chaque commande (helper
`lock_store`) et dans la boucle de la barre système (toutes les 3 s), qui
émet déjà `profiles-status-changed` : un profil créé dans le terminal apparaît
dans l'app sans redémarrage.

## 3. Comportement

### `claude-launcher` (TUI)

- En-tête : nom, version, thème et style de barres courants, dossier courant.
- Liste : pastille dans la couleur du badge (truecolor), nom, statut (Desktop
  ouvert, CLI ouverte), usage 5 h / 7 j si connu, compte CLI. Colonnes
  alignées.
- Usage : une barre par fenêtre (10 cellules) suivie du pourcentage, verte,
  jaune à partir de 50 %, rouge à partir de 80 %. En fenêtre étroite la barre
  rétrécit puis disparaît avant que le texte soit coupé.
- Thèmes (`t` passe au suivant) : Sobre (défaut, couleurs ANSI de base, la
  palette du terminal décide, pas de texte grisé), Classique (accent
  terracotta, texte secondaire grisé), Contraste élevé, Claude (terracotta
  seul), Monochrome (gras et inverse seulement).
- Barres (`b` passe au style suivant) : Fines (défaut, `━━━━──────`), Blocs
  (`████░░░░░░`), Précises (blocs au huitième de cellule), Points
  (`●●●○○○`), Crochets (`[###-----]`).
- Le choix de `t` et `b` est enregistré dans les settings de l'app
  (`cliTheme` et `cliBars` de `profiles.json`, absents par défaut). Une valeur
  inconnue revient au défaut ; l'enregistrement des settings depuis l'app,
  qui ne connaît pas ces champs, les conserve. `--theme <nom>` et
  `--bars <nom>` s'appliquent à une seule exécution (identifiant ou nom
  affiché, en français ou en anglais).
- La sélection inverse seulement le nom du profil : un style étendu à toute
  la ligne faisait dessiner l'email au bout de la ligne sélectionnée dans
  Windows Terminal.
- Dernière ligne : « + Nouveau profil ».
- Clavier : flèches ou j/k, Entrée lance, `n` nouveau profil, `r`
  rafraîchir, `t` thème, `b` barres, `q` / Échap / Ctrl+C quitte (code 0
  sans lancement).
- Formulaire de création : nom, couleur (6 préréglages de l'app ou hex
  personnalisé), variables d'environnement (`CLE=valeur`, séparées par `;`),
  case « appliquer aussi à Claude Desktop ». Tab / Maj+Tab entre les champs,
  Entrée valide, Échap annule. Erreurs affichées dans le formulaire.
- Au lancement : le terminal est restauré (écran alternatif quitté), une
  ligne indique le profil et le dossier, puis claude prend le relais.

### `claude-launcher start <profil>`

- Le nom peut être entre guillemets ou en plusieurs mots
  (`start compte perso`). Après `--`, les arguments sont passés à claude
  (`start perso -- --resume`).
- Résolution, dans l'ordre : nom exact (insensible à la casse), identifiant
  exact, slug du texte saisi égal à l'identifiant (`"Compte Perso"` trouve
  `compte-perso`, accents compris), préfixe unique du nom. Plusieurs
  candidats : erreur « ambigu » avec la liste.
- Profil introuvable : message sur stderr, liste des profils, code 1.

### `list`

Tableau texte (nom, id, statut, usage) ou `--json` pour les scripts. Codes de
sortie : 0 succès, 1 erreur d'exécution, 2 erreur d'usage.

### i18n

`i18n.rs` gagne `CliStrings` (fr et en, les autres langues retombent sur
l'anglais). La langue est celle des settings de l'app (`settings.language`).

## 4. Arrivée dans le PATH

Le module `cli_path.rs` (lib) gère l'installation, partagé entre l'app
(Settings) et la commande `claude-launcher path ...`.

- Windows : ajoute le dossier de l'exe au PATH utilisateur
  (`HKCU\Environment\Path`, type `REG_EXPAND_SZ` conservé, comparaison
  insensible à la casse), puis diffuse `WM_SETTINGCHANGE` pour que les
  nouveaux terminaux le voient.
  - Installeur NSIS : hooks `NSIS_HOOK_POSTINSTALL` (exécute
    `claude-launcher.exe path install`) et `NSIS_HOOK_PREUNINSTALL`
    (`path uninstall`), déclarés dans `bundle.windows.nsis.installerHooks`.
    Pas de plugin NSIS nécessaire, et pas de risque de troncature du PATH par
    les chaînes NSIS limitées à 1024 caractères.
- macOS : le binaire est dans `Claude Launcher.app/Contents/MacOS`. Un lien
  symbolique `~/.local/bin/claude-launcher` est créé depuis les Settings ou
  avec `claude-launcher path install` (ce dossier est celui de l'installeur
  natif de Claude Code, donc en général déjà dans le PATH). Une app lancée
  depuis le Finder n'a qu'un PATH minimal : pour savoir si `~/.local/bin` est
  dans le PATH d'un nouveau terminal, le PATH du shell de connexion
  interactif de l'utilisateur est lu (`$SHELL -ilc`, 3 s maximum). S'il
  manque, les Settings et la commande l'indiquent.
- Linux : deb/rpm installent le binaire dans `/usr/bin` ; les Settings
  affichent alors « installé » sans bouton (le paquet en est responsable).
  AppImage : le binaire est dans un montage temporaire, un lien casserait à
  la fermeture de l'app, donc le binaire est copié dans `~/.local/bin` (à
  refaire après une mise à jour). Build manuel : même lien que macOS.
- Settings de l'app : section « Commande terminal » avec l'état (dans le
  PATH, absent du PATH, binaire introuvable) et un bouton Ajouter / Retirer.
- Dev : `pnpm cli -- <args>` (cargo run du binaire), ou
  `cargo build --bin claude-launcher` puis `target\debug\claude-launcher.exe
  path install` pour l'avoir dans le PATH.

## 5. Tests

- Parsing : sans argument, aide, version, list/--json, start avec nom en un
  ou plusieurs mots, arguments après `--`, start sans nom, commande inconnue,
  option inconnue, sous-commandes path.
- Résolution : casse, espaces, slug, accents, préfixe unique, ambiguïté,
  introuvable, priorité du match exact sur le préfixe.
- Env vars : parsing du champ `CLE=valeur; ...`.
- PATH : ajout/retrait dans une chaîne PATH (idempotent, casse, séparateur
  final), sans toucher au registre.
- `reload_if_changed` : profil créé par une seconde instance du store visible
  dans la première.
- i18n : chaînes CLI fr et en présentes.

Vérification macOS/Linux depuis Windows : `cargo check --all-targets
--target aarch64-apple-darwin` et `--target x86_64-unknown-linux-gnu`
(compilateur C et `pkg-config` remplacés par des scripts vides, un check ne
lie rien). Les tests unitaires, eux, ne tournent que sous Windows ici.

CI (`.github/workflows/build.yml`) : un job Linux (ubuntu-22.04) construit
les paquets deb, rpm et AppImage, lance `cargo test` comme le job Windows, et
échoue si les paquets deb ou rpm n'embarquent pas `/usr/bin/claude-launcher`.

## 6. Limites connues

- Windows : une CLI lancée dans le terminal courant n'est pas détectée comme
  « CLI ouverte » par le scan de l'app (le scan Windows repose sur le titre du
  terminal ouvert par l'app, et lire l'environnement de tous les process
  serait coûteux). macOS/Linux : détectée via `CML_PROFILE_ID`.
- Le PATH mis à jour n'est vu que par les terminaux ouverts après coup
  (Windows Terminal doit parfois être relancé entièrement).
- macOS : un build universel (`--target universal-apple-darwin`) doit
  embarquer `claude-launcher` dans `Contents/MacOS` ; à vérifier sur le
  premier build de la CI (seul le bundle NSIS a été construit et inspecté).
