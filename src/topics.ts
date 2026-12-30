import { topics, type Choice } from "./controls";

export type Entry = { key: string; tags: string[]; token: string };
export type Catalog = { entries: Entry[]; skipped: number; limited: boolean };
type Cards = { tags: string[] }[];
type Source = { provider: string; name: string; id: string; cards: Cards };
export type Result = Choice & { provider: string; tag: string; entry?: Entry };

function preparationLabel(
  stem: string | undefined,
  item: Choice,
  tags: string[],
  catalog?: Catalog,
) {
  if (!stem) return;
  const date = stem.slice(0, 10);
  const role = tags
    .find((tag) => tag.startsWith("role:"))
    ?.slice(5)
    .replace(/[-_]+/g, " ")
    .replace(/\b(ai|qa|ui|ux|ml)\b/gi, (word) => word.toUpperCase());
  const sameDay = catalog?.entries.some(
    (entry) => entry.key !== stem && entry.key.startsWith(date),
  );
  const description = [
    date,
    role && role[0].toUpperCase() + role.slice(1),
    sameDay && stem.slice(11).replace(/[-_]+/g, " "),
  ]
    .filter(Boolean)
    .join(" · ");
  if (!item.value || item.value === "interview:" + stem) return description;
  const kind =
    item.group === "Companies"
      ? "Company"
      : item.group === "Roles"
        ? "Role"
        : "Topic";
  return description + " · " + kind;
}

// Keep display labels separate from exact tags and source identities.
export function topicMenu(
  active: Source,
  sources: Source[],
  catalog?: Catalog,
  selected?: string,
) {
  const rows: Result[] = [];
  const key = (provider: string, id: string, tag: string) =>
    JSON.stringify([provider, id, tag]);
  function add(source: Source, current: boolean) {
    const { provider, id, name, cards } = source;
    for (const item of topics(cards)) {
      const tag = item.value;
      const label =
        tag.startsWith("interview:") && provider === "folder"
          ? "Full interview"
          : item.label;
      rows.push({
        ...item,
        label: !current && !tag ? "Use " + name : label,
        group: name + (item.group ? " · " + item.group : ""),
        detail:
          provider === "folder"
            ? preparationLabel(selected, item, cards[0]?.tags ?? [], catalog)
            : undefined,
        origin: name,
        count: current ? item.count : undefined,
        provider,
        tag,
        value: key(provider, id, tag),
        search: tag,
      });
    }
  }
  add(active, true);
  for (const entry of catalog?.entries ?? []) {
    if (
      active.provider === "folder" &&
      selected === entry.key &&
      active.cards.length
    )
      continue;
    for (const item of topics([entry]).slice(1)) {
      const tag = item.value;
      rows.push({
        label: tag === "interview:" + entry.key ? "Full interview" : item.label,
        group: "Interviews",
        detail: preparationLabel(entry.key, item, entry.tags, catalog),
        origin: "Interview",
        provider: "folder",
        entry,
        tag,
        search: tag,
        value: key("folder", entry.token, tag),
      });
    }
  }
  for (const source of sources)
    if (source.provider !== active.provider) add(source, false);
  return {
    rows,
    selectedKey: (tag: string) => key(active.provider, active.id, tag),
  };
}
