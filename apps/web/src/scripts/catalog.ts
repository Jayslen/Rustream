import type { ShortTitle, Title } from "./types";

export const kindLabel = {
  movie: "Movie",
  series: "Series",
} as const;

export const titleFilters = [
  { value: "all", label: "All titles" },
  { value: "movie", label: "Movies" },
  { value: "series", label: "Series" },
] as const;

type TitleFilter = (typeof titleFilters)[number]["value"];

export function getTitleFilter(value: string | null): TitleFilter {
  return titleFilters.find((filter) => filter.value === value)?.value ?? "all";
}

export function browsePath(filter: TitleFilter = "all", query = "") {
  const params = new URLSearchParams();

  if (filter !== "all") params.set("type", filter);
  if (query) params.set("q", query);

  return appPath(params.size ? `/titles?${params}` : "/titles");
}

export function titlePath(title: Title | ShortTitle) {
  return appPath(`/titles/${title.id}`);
}

export function watchPath(title: Title) {
  return appPath(`/watch/${title.id}`);
}

export function appPath(path: string) {
  return import.meta.env.BASE_URL.replace(/\/$/, "") + path;
}

export function splitTitle(name: string): string[] {
    const words = name.split(" ");

    if (words[0].length < 8) {
        return [name];
    }

    const middle = Math.ceil(words.length / 2);

    return [words.slice(0, middle).join(" "), words.slice(middle).join(" ")];
}
