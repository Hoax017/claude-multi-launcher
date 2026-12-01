# Spécification Technique — Claude Multi-Account Launcher (Open-Source & Multiplateforme)

## 1. Vision & Objectif
Créer une application de bureau **gratuite, open-source et multiplateforme** (Windows en priorité, puis macOS et Linux) permettant de gérer et lancer plusieurs comptes **Claude Desktop / Claude Code** en parallèle ou en alternance, sans avoir à se déconnecter/reconnecter ni maintenir manuellement des scripts `.bat` ou shell.

### Problème résolu
* Les abonnements **Claude Pro** disposent d'une fenêtre glissante de quota (5 heures) et d'une limite hebdomadaire.
* Utiliser deux abonnements Pro revient souvent moins cher qu'un palier supérieur tout en offrant deux pools de capacité distincts.
* Natif dans Claude Desktop : il n'existe aucun sélecteur de profil intégré ; utiliser `/logout` révoque la session et force une reconnexion complète.
* Les alternatives existantes sont soit payantes/fermées et limitées à macOS (ex. *Claude Switch*), soit reposent sur des scripts `.bat` peu ergonomiques.

### Principes fondamentaux
1. **100 % conforme aux CGU Anthropic :** Aucun proxy HTTP interceptant ou relayant les tokens OAuth. L'application orchestre uniquement le lancement du binaire officiel `claude.exe` (Windows) / `Claude.app` (macOS) / `claude` (Linux) avec des répertoires d'environnement isolés.
2. **Zéro-Bloat (Stockage léger) :** Ne pas dupliquer inutilement les gigaoctets de binaires/VM (`vm_bundles`) ou caches lourds entre profils.
3. **Configuration partagée intelligente :** Synchroniser ou lier les fichiers de configuration utilisateur (`CLAUDE.md`, serveurs MCP, skills, paramètres non sensibles) tout en gardant l'authentification strictement isolée par profil.

---

## 2. Stack Technique Recommandée (v1)
* **Framework Desktop & System Tray :** **Tauri v2 (Rust + TypeScript / React ou Vue)** — binaire ultra-léger (~5–10 Mo), consommation RAM minimale en arrière-plan dans le System Tray Windows, gestion native des processus OS, des jonctions/liens symboliques et des raccourcis globaux.
  *(Alternative acceptable si préférence full-JS : Electron + TypeScript, mais plus lourd en mémoire).*
* **Format de configuration interne :** JSON (`profiles.json` dans le répertoire de configuration propre au lanceur).

---

## 3. Architecture Fonctionnelle (MVP v1)

### 3.1 Gestion des Profils (`profiles`)
Chaque profil (ex. `Pro 1 - Perso`, `Pro 2 - Secondaire`, `Travail`) contient :
* `id` : identifiant unique (slug, ex. `pro-1`).
* `name` : nom affiché dans l'UI et le System Tray.
* `badgeColor` : couleur d'identification visuelle.
* `appDataDir` : chemin isolé pour les données Electron de Claude Desktop (ex. `%LOCALAPPDATA%\ClaudeLauncher\profiles\pro-1\appdata`).
* `claudeConfigDir` : chemin isolé pour `CLAUDE_CONFIG_DIR` (ex. `%LOCALAPPDATA%\ClaudeLauncher\profiles\pro-1\claude-config`).
* `status` : état détecté en temps réel (`running` avec PID, ou `stopped`).

### 3.2 Lancement Isolé & Multi-Instances
Lors du clic sur **Lancer** (depuis la fenêtre principale ou le menu System Tray) :
1. Vérification que les répertoires du profil existent (création automatique si premier lancement).
2. Détection automatique du chemin de l'exécutable officiel :
   * **Windows :** `%LOCALAPPDATA%\AnthropicClaude\claude.exe` (avec fallback recherche registre / chemin personnalisé dans les paramètres).
   * **macOS :** `/Applications/Claude.app/Contents/MacOS/Claude` (via `open -n -a Claude` avec variables injectées).
   * **Linux :** binaire `claude` dans le `PATH` ou chemin configuré.
3. Injection des variables d'environnement au processus enfant uniquement :
   * `APPDATA=<profil.appDataDir>` (Windows)
   * `CLAUDE_CONFIG_DIR=<profil.claudeConfigDir>`
4. Suivi du PID pour afficher quel(s) profil(s) sont actuellement ouverts.

### 3.3 Interface Utilisateur & System Tray
* **Icône System Tray (Zone de notification Windows / Menu bar macOS) :**
  * Clic gauche ou droit : menu rapide listant tous les profils avec pastille de statut (🟢 Ouvert / ⚪ Fermé).
  * Clic sur un profil : lance l'instance si fermée, ou met sa fenêtre au premier plan si déjà ouverte.
  * Action rapide : **« Basculer vers le profil suivant »** (utile quand un compte atteint sa limite de quota).
* **Fenêtre de gestion (Dashboard minimaliste) :**
  * Liste des profils (Ajouter, Renommer, Changer la couleur, Supprimer un profil).
  * Bouton **Importer un compte existant** : permet de copier l'état d'authentification actuel de `%APPDATA%\Claude` et `~/.claude` vers un profil du lanceur sans avoir à se reconnecter.
  * Paramètres généraux : chemin de `claude.exe`, lancement au démarrage de Windows, options de partage de configuration.

### 3.4 Partage de Configuration entre Profils (`sync-config`)
* Permettre de définir un « Profil Maître » ou un dossier partagé pour :
  * `CLAUDE.md` (instructions globales)
  * Configuration des serveurs MCP (`claude_desktop_config.json` / `.claude.json` — uniquement la section `mcpServers`)
  * Dossier `skills/` et `commands/`
* **Règle stricte :** Ne jamais partager les fichiers d'authentification (`Cookies`, `Local Storage`, `Session Storage`, `.credentials.json`).

---

## 4. Arborescence Cible du Projet

```text
claude-multi-launcher/
├── SPEC.md                     # Ce document de spécification
├── README.md                   # Documentation utilisateur et installation
├── package.json
├── src-tauri/                  # Backend Rust (Tauri v2)
│   ├── Cargo.toml
│   ├── tauri.conf.json
│   └── src/
│       ├── main.rs
│       ├── lib.rs
│       ├── profiles.rs         # CRUD profiles.json & résolution des chemins OS
│       ├── launcher.rs         # Spawn processus isolés, suivi PID, focus fenêtre
│       ├── sync.rs             # Partage sécurisé MCP / CLAUDE.md / skills
│       └── tray.rs             # Menu dynamique System Tray
└── src/                        # Frontend TypeScript (React + Tailwind CSS)
    ├── App.tsx
    ├── types/
    │   └── profile.ts
    └── components/
        ├── ProfileCard.tsx
        ├── AddProfileModal.tsx
        └── SettingsModal.tsx
```

---

## 5. Plan d'Implémentation Étape par Étape (Pour l'Agent IA)

1. **Étape 1 — Initialisation :** Générer le squelette Tauri v2 + React + TypeScript + Tailwind CSS et vérifier que le build de base compile sur Windows.
2. **Étape 2 — Module `profiles.rs` & `launcher.rs` :** Implémenter la persistance de `profiles.json`, la création des dossiers isolés et le lancement de `claude.exe` avec `APPDATA` et `CLAUDE_CONFIG_DIR` surchargés.
3. **Étape 3 — System Tray (`tray.rs`) :** Créer l'icône de barre des tâches avec menu dynamique généré depuis `profiles.json` et rafraîchissement de l'état `running`/`stopped`.
4. **Étape 4 — Interface de gestion (`src/`) :** Construire l'UI propre pour créer/éditer/lancer les profils et importer une session existante.
5. **Étape 5 — Module `sync.rs` :** Ajouter la synchronisation sélective des serveurs MCP, `skills` et `CLAUDE.md` entre profils sans toucher aux tokens de session.