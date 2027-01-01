import { topics, type Choice } from "./controls";

export type Entry = { key: string; tags: string[]; token: string };
export type Catalog = { entries: Entry[]; skipped: number; limited: boolean };
type Cards = { tags: string[] }[];
type Source = { provider: string; name: string; id: string; cards: Cards };
export type Result = Choice & { provider: string; tag: string; entry?: Entry };

export function interviewTag(tags: string[]) {
  return (
    tags.find((t) => t.startsWith("company:")) ??
    tags.find((t) => t.startsWith("interview:")) ??
    ""
  );
}

function readable(raw: string) {
  const name = raw
    .replace(/[-_]+/g, " ")
    .replace(/\b(ai|qa|ui|ux|ml)\b/gi, (word) => word.toUpperCase());
  return name.charAt(0).toUpperCase() + name.slice(1);
}

// Keep display labels separate from exact tags and source identities.
export function topicMenu(
  active: Source,
  sources: Source[],
  catalog?: Catalog,
  selected?: string,
  selectedTag?: string,
) {
  const rows: Result[] = [];
  const key = (provider: string, id: string, tag: string) =>
    JSON.stringify([provider, id, tag]);
  function interview(stem: string, tags: string[], entry?: Entry) {
    const date = stem.slice(0, 10),
      slug = stem.slice(11);
    const sameDay = catalog?.entries.some(
      (e) => e.key !== stem && e.key.startsWith(date),
    );
    const role = tags.find((t) => t.startsWith("role:"))?.slice(5);
    const tag = interviewTag(tags);
    const label = readable(tag.startsWith("company:") ? tag.slice(8) : slug);
    const detail = [date, role && readable(role), sameDay && slug]
      .filter(Boolean)
      .join(" · ");
    const raw = [stem, ...tags].join(" ");
    rows.push({
      label,
      detail,
      group: "Interviews",
      origin: "Interview",
      provider: "folder",
      entry,
      tag,
      count: entry ? undefined : active.cards.length,
      search: [detail, raw, readable(raw)].join(" "),
      value: key("folder", entry?.token ?? active.id, tag),
    });
    return { label, detail, tag };
  }
  const current =
    active.provider === "folder" && selected && active.cards.length
      ? interview(
          selected,
          Array.from(new Set(active.cards.flatMap((c) => c.tags))),
        )
      : undefined;
  for (const entry of catalog?.entries ?? []) {
    if (current && entry.key === selected) continue;
    interview(entry.key, entry.tags, entry);
  }
  if (current) {
    for (const item of topics(active.cards)) {
      const tag = item.value;
      if (tag === current.tag) continue;
      // Preserve exact saved filters, including older full-interview scopes.
      if (
        tag !== selectedTag &&
        item.count === active.cards.length &&
        (!tag || tag.startsWith("interview:") || tag.startsWith("role:"))
      )
        continue;
      rows.push({
        ...item,
        label: tag.startsWith("interview:") ? "Full interview" : item.label,
        group: current.label + " · " + (item.group ?? "Topics"),
        detail: current.detail,
        origin: "Interview",
        provider: "folder",
        tag,
        search: tag,
        value: key("folder", active.id, tag),
      });
    }
  }
  function add(source: Source, current: boolean) {
    const { provider, id, name, cards } = source;
    for (const item of topics(cards)) {
      const tag = item.value;
      rows.push({
        ...item,
        label: !current && !tag ? "Use " + name : item.label,
        group: name + (item.group ? " · " + item.group : ""),
        origin: name,
        count: current ? item.count : undefined,
        provider,
        tag,
        value: key(provider, id, tag),
        search: tag,
      });
    }
  }
  if (active.provider !== "folder") add(active, true);
  for (const source of sources)
    if (source.provider !== active.provider) add(source, false);
  return {
    rows,
    selectedKey: (tag: string) =>
      active.provider === "folder" && !current
        ? "Select interview"
        : key(active.provider, active.id, tag),
  };
}
