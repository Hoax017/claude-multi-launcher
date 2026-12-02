# Signature des apps

Sans signature : macOS bloque l'app ("endommagée"), Windows affiche SmartScreen ("éditeur inconnu").

## macOS (signature + notarisation)

Câblé dans `.github/workflows/build.yml` : il suffit d'ajouter les secrets GitHub. Sans secret, le build reste non signé.

### 1. Compte Apple Developer
- Inscription : https://developer.apple.com/programs/ (99 USD / an, en individuel suffit).

### 2. Certificat "Developer ID Application"
1. Trousseau d'accès > Assistant de certification > Demander un certificat à une autorité. Enregistrer sur le disque (`.certSigningRequest`).
2. https://developer.apple.com/account/resources/certificates > `+` > **Developer ID Application** > envoyer le `.certSigningRequest`.
3. Télécharger le `.cer`, double-clic pour l'ajouter au Trousseau.
4. Trousseau > Mes certificats > clic droit sur "Developer ID Application: ..." > Exporter > `.p12` avec un mot de passe.

### 3. Valeurs des secrets
```sh
base64 -i certificat.p12 | tr -d '\n' | pbcopy   # APPLE_CERTIFICATE (une seule ligne)
security find-identity -v -p codesigning          # APPLE_SIGNING_IDENTITY
```

Mot de passe d'app pour la notarisation : https://account.apple.com > Connexion et sécurité > Mots de passe pour les apps.

### 4. Secrets GitHub (Settings > Secrets and variables > Actions)
| Secret | Valeur |
|---|---|
| `APPLE_CERTIFICATE` | base64 du `.p12` |
| `APPLE_CERTIFICATE_PASSWORD` | mot de passe du `.p12` |
| `APPLE_SIGNING_IDENTITY` | ex. `Developer ID Application: Nom (ABCDE12345)` |
| `APPLE_ID` | e-mail du compte Apple |
| `APPLE_PASSWORD` | mot de passe d'app (pas le vrai mot de passe) |
| `APPLE_TEAM_ID` | ID d'équipe (10 caractères, page Membership) |

Sans `APPLE_ID` : signé mais pas notarisé (Gatekeeper avertit encore).

Vérifier un build : `spctl -a -vv "/Applications/Claude Launcher.app"` doit afficher `accepted` et `source=Notarized Developer ID`.

## Windows

Pas encore câblé : dépend du fournisseur choisi.

| Option | Coût | Notes |
|---|---|---|
| SignPath Foundation | gratuit | Projets open source uniquement, dossier de candidature. |
| Azure Artifact Signing (ex Trusted Signing) | ~10 USD / mois | Le plus simple en CI. Vérifier l'éligibilité (pays, individuel ou entreprise). |
| Certificat OV (Sectigo, Certum...) | ~70 à 400 USD / an | Clé sur token matériel ou HSM cloud depuis 2023, plus pénible en CI. |

SmartScreen : même signé, l'avertissement disparaît seulement quand le certificat a assez de téléchargements (réputation). Les certificats EV ne donnent plus de passe-droit.

Tauri signe via `bundle.windows.signCommand` (commande appelée sur chaque `.exe` / `.msi`).
