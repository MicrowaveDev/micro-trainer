# One interview picker · #159

[Goal](#goal) · [Flows](#flows) · [Delivery](#delivery) · [Results](#results)

## Goal

Choose the interview once from either Live or All Q&A. A first-time user with ~/MicroTrainer/interviews should never have to locate it in a file dialog. Preserve the existing custom-folder and other source flows. Base main 69b28f0. Follow [UI review](ui.md) and [the design guide](https://github.com/MicrowaveDev/app-master/blob/7f87d35509860aab5d208f1e0b58077e9b7069c0/playbooks/ui-design-review.md).

## Flows

1. **First use.** Detect the fixed standard directory locally on supported systems. Offer it directly in the existing picker with a short explanation of local JSON scanning. Selecting it once authorizes local reading without a native chooser. Remember standard access on first successful interview selection. Keep custom selection available. No silent reading of arbitrary folders, automatic selection of a company, switch away from existing sources or new permission for AI. Respect disconnect and reopen-off, saved custom paths and legacy scope. Reject symlinks, unsafe paths and recording overlap. No path argument from the webview.
2. **Live and All Q&A.** One shared searchable picker, one distinguishable row per available interview, company or readable fallback title, date and role, including same-day collisions. Show selected interview topics separately. Search across names, dates, roles and topics throughout the catalog. Keep other sources reachable. Selecting an interview uses its company or interview default. A specific topic stays scoped to that interview. Preserve context across tabs and restart. Keep source identity, card checks, consent invalidation and active-session locking intact. A selection prompt opens this picker directly.
3. **Settings.** Manage the source, count available interviews, reopen preference, change folder and disconnect. Remove the second interview dropdown and misleading active card count. Provide a clear path back to the shared picker. Keep reload for failure recovery. Preserve handling of empty, missing, stale, limited and invalid folders. Refresh discovery on menu open. Avoid new screens, indexes, watchers, migrations or new dependencies.

## Delivery

| Block | Owner and scope | Prerequisite | Check |
| --- | --- | --- | --- |
| A | Implementer, native folder access | Review | Temporary homes, safe discovery, access, refusal, restart and disconnect tests |
| B | Implementer, topic rows and existing search | Review, independent of A | Synthetic names, no tags, duplicate company/date, topic search, existing providers |
| C | Implementer, settings and shared UI | A and B | First use, keyboard and focus, selection, return, errors and compact layouts |
| D | Implementer, tests and usage docs | C | Build before npm test, offline Rust default, whisper-cpu and whisper where supported. Synthetic inputs only. |
| E | Coordinator, review and results | D | Inspect changes and rendered evidence at 360×460 and 440×540 in both themes, verify PR readiness and document remaining gaps |

One implementation session owns A–D. Coordinator owns this plan. No live data, paid calls, app installation, changes to real permissions or merge.

## Results

Independent review accepted before implementation. Check Sample → connect → dismiss → restart without switching to an empty source. Remember the selected topic with its interview when reopen is enabled even in Local or Pack off. If a tag disappears, fall back safely without inheriting permission. Route selection prompts on both tabs to the shared picker. Keep access failures recoverable from Settings. Cover failed selection with previous cards intact in the shared picker tests. Keep company, role and date searchable on one row per interview.
