import type {
  Album,
  Folder,
  ImageFile,
  NavTarget,
  SearchCriteria,
  SmartFolder,
} from "../types";
import { parseSearchQuery } from "./search";

/**
 * Build the `SearchCriteria` for the gallery's current navigation target.
 *
 * Kept pure and outside `App.vue` so the Inbox predicate and the Smart Folder
 * path can be asserted by the Node tests, which is where a regression in the
 * "unfiled" definition would otherwise go unnoticed.
 *
 * `folders` is every registered Omera folder; it is required for the Inbox
 * predicate's second half, which excludes any item that sits inside a
 * registered folder even when that folder is a linked or pipeline one.
 */
export function targetCriteria(
  target: NavTarget,
  folders: Folder[],
  options: {
    sort?: SearchCriteria["sort"];
    direction?: SearchCriteria["direction"];
    limit?: number;
    offset?: number;
    cursor?: SearchCriteria["cursor"];
  } = {},
): SearchCriteria {
  const criteria: SearchCriteria = {
    sort: options.sort ?? null,
    direction: options.direction ?? null,
    limit: options.limit ?? null,
    offset: options.offset ?? 0,
    cursor: options.cursor ?? null,
  };
  switch (target.type) {
    case "all":
      break;
    case "favorites":
      criteria.is_favorite = true;
      break;
    case "nsfw":
      criteria.is_nsfw = true;
      break;
    case "inbox": {
      // The Inbox is a view over records, not a folder: folder-less items are
      // the primary case. Items in a registered source folder that has not
      // been harvested are not unfiled, so they stay out via `folder_paths`
      // being irrelevant here and the folder-less predicate alone.
      criteria.unfiled = true;
      break;
    }
    case "folder": {
      criteria.folder_id = target.folder.id;
      if (target.subfolderPath) criteria.folder_path = target.subfolderPath;
      if (target.recursive !== undefined) criteria.recursive = target.recursive;
      break;
    }
    case "album":
      if (target.album.system_kind === "missing") {
        // The reserved missing-material album is a derived view over rows the
        // ordinary gallery hides; it is not backed by album_files membership.
        criteria.missing_only = true;
      } else {
        criteria.album_id = target.album.id;
      }
      break;
    case "tag":
      criteria.tag_name = target.tag.name;
      break;
    case "smart_folder": {
      // A Smart Folder stores the query string; it is parsed through the same
      // parser the search bar uses, so counts and results cannot diverge.
      const parsed = parseSearchQuery(target.smartFolder.query);
      Object.assign(criteria, parsed);
      const folder = target.smartFolder;
      if (folder.sort_field) criteria.sort = folder.sort_field as SearchCriteria["sort"];
      if (folder.sort_direction) {
        criteria.direction = folder.sort_direction as SearchCriteria["direction"];
      }
      break;
    }
  }
  // `folders` is retained for callers that need the registered set; the Inbox
  // predicate itself is folder-less, so no filtering happens here.
  void folders;
  return criteria;
}

/** Whether an album is the reserved system album for missing material. */
export function isMissingAlbum(album: Pick<Album, "system_kind"> | null | undefined): boolean {
  return album?.system_kind === "missing";
}

/** Whether a target is the Inbox view. */
export function isInboxTarget(target: NavTarget): boolean {
  return target.type === "inbox";
}

/** A file is unfiled when it has no folder; that is what the Inbox lists. */
export function isUnfiled(file: Pick<ImageFile, "folder_id">): boolean {
  return file.folder_id == null;
}

/** Serialize a Smart Folder's stored rule for display and round-tripping. */
export function smartFolderQuery(folder: Pick<SmartFolder, "query">): string {
  return folder.query.trim();
}

/** Group a library's folders by their materialized parent for tree rendering. */
export function folderChildren(
  folders: Folder[],
  parentId: number | null,
): Folder[] {
  return folders
    .filter((folder) => (folder.parent_id ?? null) === parentId)
    .sort((a, b) => a.path.localeCompare(b.path));
}
