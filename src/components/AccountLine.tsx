import type { AccountInfo, Profile } from "../types/profile";

function describe(account: AccountInfo): string {
  return account.organizationName
    ? `${account.email} · ${account.organizationName}`
    : account.email;
}

/**
 * Signed-in account(s) of a profile, read from local files only.
 * The CLI account is shown only when it differs from the Desktop one.
 * Renders nothing when no account could be read.
 */
export function AccountLine({
  profile,
  className = "",
}: {
  profile: Pick<Profile, "desktopAccount" | "cliAccount">;
  className?: string;
}) {
  const desktop = profile.desktopAccount ?? null;
  const cli = profile.cliAccount ?? null;
  const showCli =
    cli !== null &&
    (desktop === null ||
      cli.email.toLowerCase() !== desktop.email.toLowerCase());

  if (desktop === null && !showCli) return null;

  return (
    <div className={`min-w-0 text-neutral-400 ${className}`}>
      {desktop && (
        <p className="truncate" data-tip={describe(desktop)}>
          {desktop.email}
        </p>
      )}
      {showCli && cli && (
        <p className="truncate" data-tip={describe(cli)}>
          <span className="text-neutral-500">CLI · </span>
          {cli.email}
        </p>
      )}
    </div>
  );
}
