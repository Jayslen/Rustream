export type ArtworkImage = {
  src: string;
  preview: string;
  width: number;
  height: number;
};

type Artwork = {
  poster: ArtworkImage;
  wallpaper: ArtworkImage;
};

type TitleKind = "movie" | "series";

export type Title = {
  uuid: string;
  slug: string;
  name: string;
  kind: TitleKind;
  year: number;
  genre: string;
  length: string;
  rating: string;
  match: number;
  description: string;
  artwork: Artwork[];
  original?: boolean;
  format?: string;
  progress?: { percent: number; label: string };
};

function image(id: string): Artwork {
  const url = `https://images.unsplash.com/${id}?auto=format&fit=crop`;

  const variant = (
    width: number,
    height: number,
    previewWidth: number,
  ): ArtworkImage => ({
    src: `${url}&w=${width}&h=${height}&q=85`,
    preview: `${url}&w=${previewWidth}&h=${(height * previewWidth) / width}&q=80`,
    width,
    height,
  });

  return {
    poster: variant(1200, 1800, 360),
    wallpaper: variant(1920, 1080, 720),
  };
}

function localImage(
  file: string,
  width: number,
  height: number,
): ArtworkImage {
  const src = appPath(`/assets/${file}`);

  return {
    src,
    preview: src,
    width,
    height,
  };
}

function localArtwork(
  directory: string,
  poster: string,
  cover: string,
): Artwork {
  return {
    poster: localImage(`${directory}/poster/${poster}`, 0, 0),
    wallpaper: localImage(`${directory}/cover/${cover}`, 0, 0),
  };
}

// -----------------------------------------------------------------------------
// Featured title
// -----------------------------------------------------------------------------

export const featured: Title = {
  uuid: "5fc35203-0000-4000-8000-000000000001",
  slug: "la-la-land",
  name: "La La Land",
  kind: "movie",
  year: 2016,
  genre: "Musical / Romance",
  length: "2h 8m",
  rating: "13+",
  match: 98,
  description:
    "While navigating their careers in Los Angeles, a pianist and an aspiring actress fall in love while attempting to reconcile their aspirations for the future.",
  artwork: [
    localArtwork(
      "la-la-land-5fc35203",
      "la-la-land-5fc35203-poster-01.webp",
      "la-la-land-5fc35203-cover-01.jpg",
    ),
    localArtwork(
      "la-la-land-5fc35203",
      "la-la-land-5fc35203-poster-02.webp",
      "la-la-land-5fc35203-cover-02.jpg",
    ),
    localArtwork(
      "la-la-land-5fc35203",
      "la-la-land-5fc35203-poster-03.webp",
      "la-la-land-5fc35203-cover-03.jpg",
    ),
    localArtwork(
      "la-la-land-5fc35203",
      "la-la-land-5fc35203-poster-04.webp",
      "la-la-land-5fc35203-cover-01.jpg",
    ),
  ],
};

// Continue watching

export const continueWatching: Title[] = [];

// Trending titles

export const trending: Title[] = [
  {
    uuid: "51b64507-0000-4000-8000-000000000002",
    slug: "obsession",
    name: "Obsession",
    kind: "movie",
    year: 2025,
    genre: "Thriller",
    length: "",
    rating: "16+",
    match: 95,
    description: "",
    artwork: [
      localArtwork(
        "obsession-51b64507",
        "obsession-51b64507-poster-01.webp",
        "obsession-51b64507-cover-01.webp",
      ),
      localArtwork(
        "obsession-51b64507",
        "obsession-51b64507-poster-02.webp",
        "obsession-51b64507-cover-02.webp",
      ),
      localArtwork(
        "obsession-51b64507",
        "obsession-51b64507-poster-03.webp",
        "obsession-51b64507-cover-03.webp",
      ),
      localArtwork(
        "obsession-51b64507",
        "obsession-51b64507-poster-04.webp",
        "obsession-51b64507-cover-01.webp",
      ),
    ],
  },
];

// Catalog

export const catalog: Title[] = [featured, ...trending, ...continueWatching];

export const kindLabel = {
  movie: "Movie",
  series: "Series",
};

export const titleFilters = [
  { value: "all", label: "All titles" },
  { value: "movie", label: "Movies" },
  { value: "series", label: "Series" },
  { value: "saved", label: "My List" },
] as const;

type TitleFilter = (typeof titleFilters)[number]["value"];

export function getTitleFilter(value: string | null): TitleFilter {
  return (
    titleFilters.find((filter) => filter.value === value)?.value ?? "all"
  );
}

export function browsePath(filter: TitleFilter = "all", query = "") {
  const params = new URLSearchParams();

  if (filter !== "all") params.set("type", filter);
  if (query) params.set("q", query);

  return appPath(params.size ? `/titles?${params}` : "/titles");
}

export function titlePath(title: Title) {
  return appPath(`/titles/${title.slug}`);
}

export function watchPath(title: Title) {
  return appPath(`/watch/${title.uuid}`);
}

export function appPath(path: string) {
  return import.meta.env.BASE_URL.replace(/\/$/, "") + path;
}
