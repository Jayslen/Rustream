import type { ShortTitle, Title } from "./types";

const api = import.meta.env.PUBLIC_API;

class Api {
  static async getTitles(limit: number = 10, offset: number = 0, media_type?: string): Promise<ShortTitle[]> {
    return await fetch(`${api}/titles?limit=${limit}&offset=${offset}&media_type=${media_type}`)
      .then((res) => res.json())
      .catch(() => []);
  }

  static async getRandomTitle(): Promise<Title> {
    return await fetch(`${api}/titles/random`)
      .then((res) => res.json())
      .catch(() => null);
  }

  static async getTitle(id: string): Promise<Title> {
    return await fetch(`${api}/titles/${id}`)
      .then((res) => res.json())
      .catch(() => null);
  }

  static getImageUrl(imageId: string): string {
    return `${api}/images/${imageId}`
  }
}

export default Api;
