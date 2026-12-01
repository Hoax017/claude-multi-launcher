import { useEffect, useState, type FormEvent } from "react";
import { isMac } from "../lib/platform";
import { BRAND_PRESETS, DEFAULT_BRAND_COLOR } from "../lib/brandPalette";
import type {
  ExistingSessionInfo,
  ImportSources,
  Profile,
  SourceInspection,
} from "../types/profile";
import { BrandMark } from "./BrandMark";
import { ImportSourceField } from "./ImportSourceField";
import { EnvVarsEditor } from "./EnvVarsEditor";

export type ProfileModalMode = "create" | "edit" | "import";

export interface AddProfileModalProps {
  open: boolean;
  mode: ProfileModalMode;
  initialProfile?: Profile | null;
  existingSession?: ExistingSessionInfo | null;
  busy: boolean;
  onClose: () => void;
  onSubmit: (payload: {
    name: string;
    badgeColor: string;
    mode: ProfileModalMode;
    profileId?: string;
    sources?: ImportSources;
    envVars: Record<string, string>;
    envApplyToDesktop: boolean;
  }) => Promise<void>;
}

export function AddProfileModal({
  open,
  mode,
  initialProfile,
  existingSession,
  busy,
  onClose,
  onSubmit,
}: AddProfileModalProps) {
  const [name, setName] = useState("");
  const [badgeColor, setBadgeColor] = useState(DEFAULT_BRAND_COLOR);
  const [localError, setLocalError] = useState<string | null>(null);
  const [appDataSource, setAppDataSource] = useState("");
  const [claudeCodeSource, setClaudeCodeSource] = useState("");
  const [envVars, setEnvVars] = useState<Record<string, string>>({});
  const [envApplyToDesktop, setEnvApplyToDesktop] = useState(false);
  const [appDataCheck, setAppDataCheck] = useState<SourceInspection | null>(
    null
  );
  const [claudeCodeCheck, setClaudeCodeCheck] =
    useState<SourceInspection | null>(null);

  useEffect(() => {
    if (!open) return;
    setLocalError(null);
    setEnvVars(mode === "edit" && initialProfile ? { ...initialProfile.envVars } : {});
    setEnvApplyToDesktop(
      mode === "edit" && initialProfile ? initialProfile.envApplyToDesktop : false
    );
    if (mode === "edit" && initialProfile) {
      setName(initialProfile.name);
      setBadgeColor(initialProfile.badgeColor);
    } else if (mode === "import") {
      setName("Compte principal");
      setBadgeColor(DEFAULT_BRAND_COLOR);
      setAppDataSource(existingSession?.appDataClaudeDir ?? "");
      setClaudeCodeSource("");
    } else {
      setName("");
      setBadgeColor(DEFAULT_BRAND_COLOR);
    }
  }, [open, mode, initialProfile, existingSession]);

  if (!open) return null;

  const title =
    mode === "edit"
      ? "Modifier le profil"
      : mode === "import"
      ? "Importer un compte existant"
      : "Nouveau profil isolé";

  const submitLabel =
    mode === "edit"
      ? "Enregistrer"
      : mode === "import"
      ? "Importer et créer"
      : "Créer le profil";

  const hasImportSource = Boolean(
    appDataSource.trim() || claudeCodeSource.trim()
  );

  const hasBlockingError =
    (Boolean(appDataSource.trim()) && appDataCheck?.level === "error") ||
    (Boolean(claudeCodeSource.trim()) && claudeCodeCheck?.level === "error");

  const handleSubmit = async (e: FormEvent) => {
    e.preventDefault();
    const trimmed = name.trim();
    if (!trimmed) {
      setLocalError("Veuillez saisir un nom de profil.");
      return;
    }
    if (!/^#[0-9a-fA-F]{6}$/.test(badgeColor.trim())) {
      setLocalError("Couleur invalide (format attendu : #RRGGBB).");
      return;
    }

    if (mode === "import" && !hasImportSource) {
      setLocalError("Choisissez au moins un dossier source à importer.");
      return;
    }
    if (mode === "import" && hasBlockingError) {
      setLocalError(
        "Un dossier source n'a pas la bonne structure. Corrigez-le ou videz le champ."
      );
      return;
    }

    setLocalError(null);
    await onSubmit({
      name: trimmed,
      badgeColor: badgeColor.trim().toUpperCase(),
      mode,
      profileId: initialProfile?.id,
      envVars,
      envApplyToDesktop,
      sources:
        mode === "import"
          ? {
              appDataClaudeDir: appDataSource.trim() || null,
              claudeCodeDir: claudeCodeSource.trim() || null,
            }
          : undefined,
    });
  };

  return (
    <div className="fixed inset-0 z-50 flex items-center justify-center bg-black/70 p-4 backdrop-blur-xs">
      <div className="max-h-[92vh] w-full max-w-2xl overflow-y-auto rounded-2xl border border-neutral-800 bg-neutral-900 p-6 shadow-2xl">
        <div className="flex items-center justify-between pb-4 border-b border-neutral-800">
          <h2 className="text-base font-semibold text-neutral-100">{title}</h2>
          <button
            type="button"
            onClick={onClose}
            className="rounded-lg px-2 py-1 text-xs text-neutral-400 hover:bg-neutral-800 hover:text-neutral-200 cursor-pointer"
          >
            Fermer
          </button>
        </div>

        <form onSubmit={handleSubmit} className="mt-5 space-y-5">
          <div className="flex items-center gap-4">
            <BrandMark
              color={badgeColor}
              size={60}
              label={name || "Aperçu du profil"}
              className="shrink-0 shadow-md"
            />
            <div className="flex-1 space-y-1.5">
              <label
                htmlFor="profile-name"
                className="block text-xs font-medium text-neutral-300"
              >
                Nom du profil
              </label>
              <input
                id="profile-name"
                type="text"
                autoFocus
                value={name}
                onChange={(e) => setName(e.target.value)}
                placeholder="Ex. Pro 1, Travail, Perso"
                className="w-full rounded-lg border border-neutral-700 bg-neutral-950 px-3 py-2 text-sm text-neutral-100 placeholder:text-neutral-500 focus:border-[#D97757] focus:outline-none"
              />
            </div>
          </div>

          <div className="space-y-2">
            <span className="block text-xs font-medium text-neutral-300">
              Couleur d'identification
            </span>
            <div className="flex flex-wrap items-center gap-2">
              {BRAND_PRESETS.map((preset) => {
                const selected =
                  badgeColor.toUpperCase() === preset.bg.toUpperCase();
                return (
                  <button
                    key={preset.id}
                    type="button"
                    onClick={() => setBadgeColor(preset.bg)}
                    title={preset.label}
                    className={`rounded-xl p-1 transition cursor-pointer ${
                      selected
                        ? "ring-2 ring-white ring-offset-2 ring-offset-neutral-900"
                        : "opacity-80 hover:opacity-100"
                    }`}
                  >
                    <BrandMark
                      color={preset.bg}
                      size={32}
                      label={preset.label}
                    />
                  </button>
                );
              })}

              <label className="ml-auto flex items-center gap-2 rounded-lg border border-neutral-700 bg-neutral-950 px-2.5 py-1.5 text-xs text-neutral-300 cursor-pointer">
                <input
                  type="color"
                  value={
                    /^#[0-9a-fA-F]{6}$/.test(badgeColor)
                      ? badgeColor
                      : DEFAULT_BRAND_COLOR
                  }
                  onChange={(e) => setBadgeColor(e.target.value.toUpperCase())}
                  className="h-4 w-4 cursor-pointer border-0 bg-transparent p-0"
                />
                <span className="font-mono">{badgeColor.toUpperCase()}</span>
              </label>
            </div>
          </div>

          {mode === "import" && (
            <div className="rounded-xl border border-neutral-800 bg-neutral-950/70 p-3.5 space-y-3 text-xs">
              <p className="font-medium text-neutral-200">
                Dossiers sources à importer
              </p>
              <ImportSourceField
                id="import-appdata"
                kind="claudeDesktop"
                label="Claude Desktop (dossier de données)"
                hint={
                  isMac
                    ? "Le dossier qui contient Local State, Local Storage et Network/Cookies. Ex. ~/Library/Application Support/Claude."
                    : "Le dossier qui contient Local State, Local Storage et Network\\Cookies. Ex. %LOCALAPPDATA%\\Claude-Data\\claude_xxx ou ton dossier perso."
                }
                value={appDataSource}
                onChange={setAppDataSource}
                onInspection={setAppDataCheck}
              />
              <ImportSourceField
                id="import-claude-code"
                kind="claudeCode"
                label="Claude Code en terminal (optionnel)"
                hint="Seulement si tu utilises la CLI claude avec ce compte. Claude Code dans l'app Desktop utilise déjà le dossier ci-dessus. Laisse vide sinon."
                value={claudeCodeSource}
                onChange={setClaudeCodeSource}
                onInspection={setClaudeCodeCheck}
              />
              {!claudeCodeSource && existingSession?.claudeCodeDir && (
                <button
                  type="button"
                  onClick={() =>
                    setClaudeCodeSource(existingSession.claudeCodeDir ?? "")
                  }
                  className="-mt-1 text-left text-[11px] text-neutral-500 underline decoration-dotted hover:text-neutral-300 cursor-pointer"
                >
                  Utiliser {existingSession.claudeCodeDir} (CLI de ce poste)
                </button>
              )}
              {!hasImportSource && (
                <p className="text-amber-400">
                  Aucun dossier source. Choisissez-en au moins un avec
                  Parcourir.
                </p>
              )}
              <p className="text-neutral-500">
                Les champs sont pré-remplis avec les dossiers détectés. Les
                caches lourds et vm_bundles sont ignorés lors de la copie.
              </p>
            </div>
          )}

          <EnvVarsEditor
            value={envVars}
            onChange={setEnvVars}
            applyToDesktop={envApplyToDesktop}
            onApplyToDesktopChange={setEnvApplyToDesktop}
          />

          {localError && (
            <p className="text-xs text-red-400" role="alert">
              {localError}
            </p>
          )}

          <div className="flex items-center justify-end gap-2 pt-2">
            <button
              type="button"
              onClick={onClose}
              className="rounded-lg px-3.5 py-2 text-xs font-medium text-neutral-300 hover:bg-neutral-800 cursor-pointer"
            >
              Annuler
            </button>
            <button
              type="submit"
              disabled={
                busy ||
                (mode === "import" && (!hasImportSource || hasBlockingError))
              }
              className="rounded-lg bg-[#D97757] px-4 py-2 text-xs font-semibold text-white hover:bg-[#c56748] disabled:opacity-50 cursor-pointer"
            >
              {busy ? "Traitement..." : submitLabel}
            </button>
          </div>
        </form>
      </div>
    </div>
  );
}
