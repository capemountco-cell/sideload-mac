<!-- LOVABLE:BEGIN -->
> [!IMPORTANT]
> This project is connected to [Lovable](https://lovable.dev). Avoid rewriting
> published git history — force pushing, or rebasing/amending/squashing commits
> that are already pushed — as it rewrites history on Lovable's side and the
> user will likely lose their project history.
>
> Commits you push to the connected branch sync back to Lovable and show up in
> the editor, so keep the branch in a working state.

## What Lovable manages

Rules outside this block are the project's own. Change the pieces below in
Lovable, not by hand. With the [Lovable MCP](https://mcp.lovable.dev)
connected, `send_message` asks Lovable to do it; otherwise ask the user to
use the editor.

- **Database.** Do not add or edit `supabase/migrations/` or `drizzle/`.
  Ask Lovable to change the schema.
- **Generated files.** Do not edit a file whose header says it is automatically
  generated.
- **AI gateway.** Keep model calls on Lovable's gateway, and keep
  `LOVABLE_API_KEY` out of browser code.
- **Connectors.** Lovable provides native connectors. `list_connectors` shows
  which are enabled; `add_connector` only returns the dashboard link. When a
  connector is enabled, calls go through the connector gateway and need
  `LOVABLE_API_KEY`. When Lovable does not provide one, users can bring their
  own key and store it in Secrets.
- **Secrets.** Lovable manages them. Do not put secret values in the repo.
<!-- LOVABLE:END -->

- Keep the Sideload marketing page in `src/routes/index.tsx` with its static app preview; there is no app installation logic on the website.
- Keep visual tokens and the supplied 700px responsive rules in `src/styles.css`; scope content-box sizing to the marketing page to preserve the reference HTML geometry despite Tailwind's reset.
- Load Google Fonts through the root head links; keep the download destination in one shared constant for all Mac download links.
- The `/pc` page (`src/routes/pc.tsx`) is the Windows download page; its link serves the newest `Sideload.exe` release of this repository.
- The Sideload app code lives in `sideload/` (a Rust workspace): `sideload/engine` signs and installs an .ipa, `sideload/windows` is Sideload for Windows. `.github/workflows/windows.yml` builds `Sideload.exe` on Windows and publishes it as the latest release on every push to `main` that touches `sideload/`. The Mac app's Swift code is still in the mailboxapp repository.
