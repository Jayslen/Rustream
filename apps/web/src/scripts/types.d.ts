export interface TitleImage {
  id: string;
  image_type: "poster" | "cover";
};

export interface Genre {
  id: string;
  name: string;
};

export interface Credit {
  person_id: string;
  name: string;
  credit_type: "director" | "writer" | "actor";
  position: number;
};

export interface ShortTitle {
  id: string;
  title: string;
  media_type: "movie" | "series";
  release_year: number;
  images: TitleImage[] | null;
  genres: Genre[] | null;
}

export interface Title {
  id: string;
  title: string;
  media_type: "movie" | "series";
  plot: string;
  release_year: number;
  images: TitleImage[] | null;
  genres: Genre[] | null;
  credits: Credit[] | null;
};
