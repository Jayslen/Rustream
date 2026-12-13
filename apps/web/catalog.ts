import titles from "./mock/titles.json";

export type TitleImage = {
  id: string;
  path: string;
  image_type: "poster" | "cover";
};

export type Genre = {
  id: string;
  name: string;
};

export type Credit = {
  person_id: string;
  name: string;
  credit_type: "director" | "writer" | "actor";
  position: number;
};

export type Title = {
  id: string;
  title: string;
  media_type: "movie" | "series";
  plot: string;
  release_year: number;
  images: TitleImage[] | null;
  genres: Genre[] | null;
  credits: Credit[] | null;
};

export const catalog = titles as Title[];
export const recently_added: Title = catalog[0];
export const continueWatching: Title[] = [];
export const trending: Title[] = catalog.slice(1);

export const kindLabel = {
  movie: "Movie",
  series: "Series",
} as const;

export const titleFilters = [
  { value: "all", label: "All titles" },
  { value: "movie", label: "Movies" },
  { value: "series", label: "Series" },
  { value: "saved", label: "My List" },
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

export function titlePath(title: Title) {
  return appPath(`/titles/${title.id}`);
}

export function watchPath(title: Title) {
  return appPath(`/watch/${title.id}`);
}

export function appPath(path: string) {
  return import.meta.env.BASE_URL.replace(/\/$/, "") + path;
}
