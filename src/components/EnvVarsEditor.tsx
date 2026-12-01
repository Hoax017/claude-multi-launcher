import { useMemo, useState } from "react";
import {
  ENV_CATALOG,
  ENV_CATEGORY_LABELS,
  type EnvVarCategory,
  type EnvVarSpec,
} from "../lib/envCatalog";

export interface EnvVarsEditorProps {
  value: Record<string, string>;
  onChange: (next: Record<string, string>) => void;
  applyToDesktop: boolean;
  onApplyToDesktopChange: (next: boolean) => void;
}

type Tab = EnvVarCategory | "set";

const CATALOG_NAMES = new Set(ENV_CATALOG.map((v) => v.name));
const NAME_RE = /^[A-Za-z_][A-Za-z0-9_]*$/;
const PAGE = 30;

const TYPE_HINT: Record<EnvVarSpec["type"], string> = {
  boolean: "interrupteur",
  number: "nombre",
  enum: "choix",
  string: "texte",
  secret: "secret",
};

const CATEGORY_COUNTS = ENV_CATALOG.reduce<Record<string, number>>((acc, v) => {
  acc[v.category] = (acc[v.category] ?? 0) + 1;
  return acc;
}, {});

const fieldCls =
  "w-44 rounded-lg border border-neutral-700 bg-neutral-950 px-2.5 py-1.5 text-xs text-neutral-100 placeholder:text-neutral-500 focus:border-[#D97757] focus:outline-none";

function Switch({
  checked,
  onChange,
  label,
}: {
  checked: boolean;
  onChange: (v: boolean) => void;
  label: string;
}) {
  return (
    <button
      type="button"
      role="switch"
      aria-checked={checked}
      aria-label={label}
      onClick={() => onChange(!checked)}
      className={`relative h-6 w-11 shrink-0 rounded-full transition cursor-pointer ${
        checked ? "bg-[#D97757]" : "bg-neutral-700"
      }`}
    >
      <span
        className={`absolute top-1 h-4 w-4 rounded-full bg-white shadow transition-all ${
          checked ? "left-6" : "left-1"
        }`}
      />
    </button>
  );
}

function Control({
  spec,
  value,
  set,
}: {
  spec: EnvVarSpec;
  value: string | undefined;
  set: (v: string | undefined) => void;
}) {
  const fromInput = (v: string) => set(v === "" ? undefined : v);
  const placeholder = spec.default ? `Défaut : ${spec.default}` : "Non défini";

  switch (spec.type) {
    case "boolean":
      return (
        <div className="flex w-44 items-center justify-end gap-2">
          <span className="text-[11px] text-neutral-500">
            {value !== undefined ? "Activé" : "Désactivé"}
          </span>
          <Switch
            label={spec.name}
            checked={value !== undefined && value !== "0" && value.toLowerCase() !== "false"}
            onChange={(on) => set(on ? "1" : undefined)}
          />
        </div>
      );
    case "number":
      return (
        <input
          type="number"
          inputMode="numeric"
          value={value ?? ""}
          placeholder={placeholder}
          onChange={(e) => fromInput(e.target.value)}
          className={fieldCls}
        />
      );
    case "enum":
      return (
        <select
          value={value ?? ""}
          onChange={(e) => fromInput(e.target.value)}
          className={`${fieldCls} cursor-pointer`}
        >
          <option value="">{placeholder}</option>
          {(spec.values ?? []).map((v) => (
            <option key={v} value={v}>
              {v}
            </option>
          ))}
          {value !== undefined && !(spec.values ?? []).includes(value) && (
            <option value={value}>{value}</option>
          )}
        </select>
      );
    case "secret":
      return (
        <input
          type="password"
          autoComplete="off"
          value={value ?? ""}
          placeholder="Non défini"
          onChange={(e) => fromInput(e.target.value)}
          className={fieldCls}
        />
      );
    default:
      return (
        <input
          type="text"
          value={value ?? ""}
          placeholder={placeholder}
          onChange={(e) => fromInput(e.target.value)}
          className={fieldCls}
        />
      );
  }
}

function VarRow({
  spec,
  value,
  set,
}: {
  spec: EnvVarSpec;
  value: string | undefined;
  set: (v: string | undefined) => void;
}) {
  const isSet = value !== undefined;
  return (
    <li
      className={`flex items-center gap-4 rounded-xl border px-3.5 py-3 ${
        isSet ? "border-[#D97757]/40 bg-[#D97757]/5" : "border-neutral-800 bg-neutral-900/60"
      }`}
    >
      <div className="min-w-0 flex-1 space-y-1">
        <p className="text-[13px] leading-snug text-neutral-100">{spec.description}</p>
        <p className="flex flex-wrap items-center gap-x-2 text-[11px] text-neutral-500">
          <code className="font-mono text-neutral-400">{spec.name}</code>
          <span>· {TYPE_HINT[spec.type]}</span>
        </p>
      </div>
      <div className="flex shrink-0 items-center gap-1.5">
        <Control spec={spec} value={value} set={set} />
        <button
          type="button"
          title="Réinitialiser"
          aria-label={`Réinitialiser ${spec.name}`}
          onClick={() => set(undefined)}
          className={`h-7 w-7 rounded-md text-neutral-500 hover:bg-neutral-800 hover:text-neutral-200 cursor-pointer ${
            isSet && spec.type !== "boolean" ? "" : "invisible"
          }`}
        >
          ×
        </button>
      </div>
    </li>
  );
}

/** Collapsible editor for the Claude Code environment variables of a profile. */
export function EnvVarsEditor({
  value,
  onChange,
  applyToDesktop,
  onApplyToDesktopChange,
}: EnvVarsEditorProps) {
  const [query, setQuery] = useState("");
  const [tab, setTab] = useState<Tab>("set");
  const [limit, setLimit] = useState(PAGE);
  const [customName, setCustomName] = useState("");
  const [customValue, setCustomValue] = useState("");

  const setVar = (name: string, v: string | undefined) => {
    const next = { ...value };
    if (v === undefined) delete next[name];
    else next[name] = v;
    onChange(next);
  };

  const definedCount = Object.keys(value).length;
  const customVars = Object.keys(value).filter((n) => !CATALOG_NAMES.has(n));
  const q = query.trim().toLowerCase();

  const filtered = useMemo(
    () =>
      ENV_CATALOG.filter((spec) => {
        if (q) {
          return (
            spec.name.toLowerCase().includes(q) || spec.description.toLowerCase().includes(q)
          );
        }
        if (tab === "set") return spec.name in value;
        return spec.category === tab;
      }),
    [q, tab, value]
  );
  const shown = filtered.slice(0, limit);
  const hasSecret = ENV_CATALOG.some((s) => s.type === "secret" && s.name in value);

  const pickTab = (t: Tab) => {
    setTab(t);
    setQuery("");
    setLimit(PAGE);
  };

  const addCustom = () => {
    const name = customName.trim().toUpperCase();
    if (!NAME_RE.test(name) || name === "CLAUDE_CONFIG_DIR" || !customValue) return;
    setVar(name, customValue);
    setCustomName("");
    setCustomValue("");
  };

  const tabs: { id: Tab; label: string; count: number }[] = [
    { id: "set", label: "Définies", count: definedCount },
    ...(Object.keys(ENV_CATEGORY_LABELS) as EnvVarCategory[]).map((c) => ({
      id: c,
      label: ENV_CATEGORY_LABELS[c],
      count: CATEGORY_COUNTS[c] ?? 0,
    })),
  ];

  return (
    <details className="group rounded-xl border border-neutral-800 bg-neutral-950/40">
      <summary className="flex cursor-pointer list-none items-center justify-between px-4 py-3 select-none">
        <span>
          <span className="block text-sm font-medium text-neutral-200">
            Avancé : variables d'environnement
          </span>
          <span className="block text-[11px] text-neutral-500">
            {definedCount > 0
              ? `${definedCount} variable${definedCount > 1 ? "s" : ""} définie${definedCount > 1 ? "s" : ""} pour ce profil`
              : "Réglages Claude Code propres à ce profil"}
          </span>
        </span>
        <span className="text-lg text-neutral-500 transition group-open:rotate-90">›</span>
      </summary>

      <div className="space-y-4 border-t border-neutral-800 px-4 py-4">
        <div className="flex items-center justify-between gap-4 rounded-xl bg-neutral-900 px-3.5 py-3">
          <div>
            <p className="text-[13px] text-neutral-100">Appliquer aussi à l'app Desktop</p>
            <p className="text-[11px] text-neutral-500">
              Par défaut, ces variables ne servent qu'au CLI. Effet au prochain lancement.
            </p>
          </div>
          <Switch
            label="Appliquer aussi à l'app Desktop"
            checked={applyToDesktop}
            onChange={onApplyToDesktopChange}
          />
        </div>

        <input
          type="search"
          value={query}
          onChange={(e) => {
            setQuery(e.target.value);
            setLimit(PAGE);
          }}
          placeholder="Rechercher une variable (ex. telemetry, proxy, model)"
          className="w-full rounded-lg border border-neutral-700 bg-neutral-950 px-3 py-2 text-sm text-neutral-100 placeholder:text-neutral-500 focus:border-[#D97757] focus:outline-none"
        />

        {!q && (
          <div className="flex flex-wrap gap-1.5">
            {tabs.map((t) => (
              <button
                key={t.id}
                type="button"
                onClick={() => pickTab(t.id)}
                className={`rounded-full px-3 py-1 text-xs transition cursor-pointer ${
                  tab === t.id
                    ? "bg-[#D97757] text-white"
                    : "bg-neutral-800 text-neutral-300 hover:bg-neutral-700"
                }`}
              >
                {t.label}
                <span className={tab === t.id ? "ml-1.5 text-white/75" : "ml-1.5 text-neutral-500"}>
                  {t.count}
                </span>
              </button>
            ))}
          </div>
        )}

        {hasSecret && (
          <p className="rounded-lg border border-amber-700/50 bg-amber-950/30 px-3 py-2 text-xs text-amber-300">
            Les clés et jetons sont enregistrés en clair dans profiles.json sur ce poste.
          </p>
        )}

        <ul className="max-h-[420px] space-y-2 overflow-y-auto pr-1">
          {shown.length === 0 && (
            <li className="rounded-xl border border-dashed border-neutral-800 px-4 py-6 text-center text-xs text-neutral-500">
              {tab === "set" && !q
                ? "Aucune variable définie. Choisis une catégorie ou fais une recherche."
                : "Aucune variable ne correspond."}
            </li>
          )}
          {shown.map((spec) => (
            <VarRow
              key={spec.name}
              spec={spec}
              value={value[spec.name]}
              set={(v) => setVar(spec.name, v)}
            />
          ))}
          {filtered.length > shown.length && (
            <li className="text-center">
              <button
                type="button"
                onClick={() => setLimit((l) => l + PAGE)}
                className="rounded-lg px-3 py-1.5 text-xs text-neutral-400 hover:bg-neutral-800 hover:text-neutral-200 cursor-pointer"
              >
                Afficher plus ({filtered.length - shown.length} restantes)
              </button>
            </li>
          )}
        </ul>

        <div className="space-y-2 rounded-xl border border-neutral-800 px-3.5 py-3">
          <p className="text-[13px] text-neutral-200">Variable personnalisée</p>
          <p className="text-[11px] text-neutral-500">Pour une variable absente de la liste.</p>
          {customVars.map((name) => (
            <div key={name} className="flex items-center gap-2">
              <code className="w-52 truncate font-mono text-xs text-[#f0a488]">{name}</code>
              <input
                value={value[name]}
                onChange={(e) => setVar(name, e.target.value || undefined)}
                className={`${fieldCls} flex-1`}
              />
              <button
                type="button"
                onClick={() => setVar(name, undefined)}
                className="h-7 w-7 rounded-md text-neutral-500 hover:bg-neutral-800 hover:text-red-300 cursor-pointer"
                title="Supprimer"
              >
                ×
              </button>
            </div>
          ))}
          <div className="flex items-center gap-2">
            <input
              value={customName}
              onChange={(e) => setCustomName(e.target.value)}
              placeholder="NOM_DE_LA_VARIABLE"
              className={`${fieldCls} w-52 font-mono`}
            />
            <input
              value={customValue}
              onChange={(e) => setCustomValue(e.target.value)}
              placeholder="Valeur"
              className={`${fieldCls} flex-1`}
              onKeyDown={(e) => {
                if (e.key === "Enter") {
                  e.preventDefault();
                  addCustom();
                }
              }}
            />
            <button
              type="button"
              onClick={addCustom}
              disabled={!NAME_RE.test(customName.trim()) || !customValue}
              className="rounded-lg bg-neutral-800 px-3 py-1.5 text-xs text-neutral-200 hover:bg-neutral-700 disabled:opacity-40 cursor-pointer"
            >
              Ajouter
            </button>
          </div>
        </div>
      </div>
    </details>
  );
}

export default EnvVarsEditor;
