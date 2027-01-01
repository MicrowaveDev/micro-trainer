# Write a knowledge pack from project notes

Turn two fictional notes into a UTF-8 JSON file and check it locally. Packs supply background facts for drafts only. The [optional desktop feature](../README.md#experimental-knowledge-pack) uses the same format. This exercise needs no desktop install, account, model or paid calls.

## Start with the notes

- **Trial.** The Lantern Library team emailed book return reminders to volunteers, including reader@example.invalid. Mira evaluated their replies and told the team which wording confused readers.
- **Revision.** Theo rewrote the reminder. The library team approved the wording. The notes say nothing about later return rates.

Use one entry per event. Give each a distinct ID and a title someone might search for, such as “Book return reminder trial”. In the trial text, keep the team as sender and Mira as evaluator. In the revision, distinguish Theo’s writing from the team’s approval. Omit the address and any claim that returns improved.

## Make a working copy

Use Node.js 22 and a POSIX shell such as zsh or bash. Run all commands from the repository root in the same shell. If you already have Ajv available to Node, skip the installation. For a separate installation, set `NODE_PATH` to the directory containing `ajv`.

Otherwise install Ajv temporarily using the [public validator setup](../contracts/README.md#offline-validation). This requires npm and cached packages. For a first install on a connected machine, omit `--offline`.

```sh
validator_dir="$(mktemp -d)"
npm install --offline --prefix "$validator_dir" --ignore-scripts --no-audit --no-fund ajv@6.12.6
export NODE_PATH="$validator_dir/node_modules"
```

Copy the [finished example](../contracts/knowledge-pack.example.json) and print the working file’s location.

```sh
pack_dir="$(mktemp -d)"
pack="$pack_dir/lantern.json"
cp contracts/knowledge-pack.example.json "$pack"
echo "$pack"
```

Open the printed path in a text editor. Keep numeric `version` 1, the fictional pack `name` and the two entries in `evidence`. Rewrite each `text` in your own words from the notes. Keep the example IDs for the exercise. Use optional `tags` only where supported, such as `evaluation` on the trial. Save as UTF-8.

**Optional writing prompt** for the fictional notes above

> Using only the Lantern notes, return one JSON object with version 1, name "Fictional Lantern Library" and an evidence array. Use IDs "lantern-trial" and "lantern-revision" in that order. Give each entry an id, a searchable title and self-contained text naming who did what. Omit contact details, unmeasured outcomes and all other fields.

## Review and check

Write every qualifier needed for a claim in the text itself, including any supported version, date, actor and project. The title helps local retrieval. Only text and a request position are sent for selected facts. Tags never restrict sharing. Keep anything with narrower sharing permissions outside the configured folder. A temporary file also applies across interviews until removed or closed.

Compare each action with the notes. Check every field, including the name, IDs and tags, for private details, paths, links, commands and permissions. Keep source records separate. Approval for local use gives no permission to share. The [v1 rules](../contracts/README.md#knowledge-pack-v1) cover field limits. The checker cannot verify facts, privacy or consent.

```sh
node contracts/check-knowledge-pack.cjs "$pack"
```

Expect `Knowledge pack passed schema and ID checks.`

## Break and repair one ID

Change only the second entry’s `id` from `lantern-revision` to `lantern-trial`. Save and run the same check.

```sh
node contracts/check-knowledge-pack.cjs "$pack"
```

Expect a nonzero exit and `Duplicate ID at evidence[1]`. Index 1 means the second entry. Different text still requires distinct IDs. Restore `lantern-revision`, save and rerun the command. The original success message confirms the repair.

## Attach and remove the pack offline

This optional walkthrough uses a fresh [desktop build](../README.md) on Apple silicon with `whisper` or `whisper-cpu`. You can leave the microphone, models and OpenAI key unconfigured. On other builds the file checks above still work.

1. With the sample library, choose **Try without recording**, press Enter on **What is a cache?** and check for a prepared answer. Choose **Stop**.
2. In **Settings → Question input**, choose **Type questions**. In **Answer source**, select **Local JSON** and use **Import cards** to open [contracts/cards.json](../contracts/cards.json). This gives you a fictional interview library. Sample hides the AI-assisted controls.
3. Open **Suggestions → AI-assisted → Knowledge Pack → Attach JSON…**. Choose the repaired `lantern.json`. On macOS press Shift–Command–G in the picker and paste the path printed earlier. Expect **Automatic** and **2 facts**. The file stays in memory. Choose Local before starting this offline exercise.
4. Choose **Remove pack**. Check that **Attach JSON…** returns and the pack name disappears. Choose **Done → Start typing** and submit **What is a cache?** again. The imported cards still work without the pack.

For actual [AI-assisted answers](../README.md#optional-ai-assisted-answers), review the [sharing rules](../README.md#experimental-knowledge-pack) first. Switching from **Local** to **AI-assisted** with a supported setup makes all facts eligible across interviews and topics regardless of tags, unless you previously turned sharing off. If AI-assisted was already selected with **Off** or **This topic**, choose **Use facts for all interviews** under **Knowledge Pack** to allow automatic use. OpenAI may receive up to four facts per eligible question, charge for processing and retain data. After quitting with a temporary file, attach it again and choose **Use facts with AI-assisted**. For automatic updates use a dedicated folder containing only approved packs. New and edited facts in that folder also qualify for sharing.
