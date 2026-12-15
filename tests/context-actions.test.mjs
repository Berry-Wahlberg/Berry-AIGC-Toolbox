import assert from 'node:assert/strict';
import test from 'node:test';
import {
  folderChildren,
  isInboxTarget,
  isUnfiled,
  isMissingAlbum,
  smartFolderQuery,
  targetCriteria,
} from '../src/utils/context-actions.ts';

const folders = [
  { id: 1, path: '/vault', added_at: '2026-01-01', folder_type: 'managed' },
  { id: 2, path: '/vault/Brand', added_at: '2026-01-01', folder_type: 'managed', parent_id: 1 },
  { id: 3, path: '/vault/Brand/2026', added_at: '2026-01-01', folder_type: 'managed', parent_id: 2 },
];

test('Inbox is the folder-less predicate, not a folder row', () => {
  const criteria = targetCriteria({ type: 'inbox' }, folders);
  assert.equal(criteria.unfiled, true);
  assert.equal(criteria.folder_id ?? null, null);
  assert.equal(criteria.folder_paths ?? null, null);
  assert.equal(isInboxTarget({ type: 'inbox' }), true);
  assert.equal(isInboxTarget({ type: 'all' }), false);
});

test('unfiled means no folder, and a removed folder leaves items unfiled', () => {
  assert.equal(isUnfiled({ folder_id: null }), true);
  assert.equal(isUnfiled({ folder_id: undefined }), true);
  assert.equal(isUnfiled({ folder_id: 4 }), false);
});

test('Inbox criteria pairs with keyset pagination like any other view', () => {
  const criteria = targetCriteria({ type: 'inbox' }, folders, {
    sort: 'modified_at',
    direction: 'desc',
    limit: 50,
    cursor: { sort_value: '1700000000', id: 9 },
  });
  assert.equal(criteria.unfiled, true);
  assert.equal(criteria.limit, 50);
  assert.equal(criteria.cursor?.id, 9);
  assert.equal(criteria.sort, 'modified_at');
});

test('a tag target filters by name so folder tags and direct tags agree', () => {
  const criteria = targetCriteria(
    { type: 'tag', tag: { id: 7, name: 'Brand refresh', created_at: '' } },
    folders,
  );
  assert.equal(criteria.tag_name, 'Brand refresh');
  assert.equal(criteria.tag_id ?? null, null);
});

test('Smart Folder runs through the shared query grammar', () => {
  const smartFolder = {
    id: 1,
    name: 'Wide Flux',
    query: 'model:flux width:>=2000 rating:>=8',
    grammar_version: 1,
    sort_field: 'rating',
    sort_direction: 'desc',
    created_at: '',
    updated_at: '',
  };
  const target = { type: 'smart_folder', smartFolder };
  const criteria = targetCriteria(target, folders);
  assert.equal(criteria.model_name, 'flux');
  assert.equal(criteria.min_width, 2000);
  assert.equal(criteria.min_rating, 8);
  assert.equal(criteria.sort, 'rating');
  assert.equal(criteria.direction, 'desc');
  assert.equal(smartFolderQuery(smartFolder), 'model:flux width:>=2000 rating:>=8');
});

test('an invalid Smart Folder rule parses to nothing rather than throwing', () => {
  const smartFolder = {
    id: 2,
    name: 'Broken',
    query: 'width:[[[ steps:%%%',
    grammar_version: 1,
    created_at: '',
    updated_at: '',
  };
  const criteria = targetCriteria({ type: 'smart_folder', smartFolder }, folders);
  assert.equal(criteria.min_width ?? null, null);
  assert.equal(criteria.text ?? null, null);
});

test('folder children are grouped by the materialized tree', () => {
  assert.deepEqual(folderChildren(folders, null).map(f => f.id), [1]);
  assert.deepEqual(folderChildren(folders, 1).map(f => f.id), [2]);
  assert.deepEqual(folderChildren(folders, 2).map(f => f.id), [3]);
  assert.deepEqual(folderChildren(folders, 99), []);
});

test('the reserved missing album filters to missing rows instead of album membership', () => {
  const missingAlbum = { id: 1, name: '__omera_missing_media__', system_kind: 'missing' };
  const userAlbum = { id: 2, name: 'Reference' };

  const missingCriteria = targetCriteria({ type: 'album', album: missingAlbum }, folders);
  assert.equal(missingCriteria.missing_only, true);
  assert.equal(missingCriteria.album_id ?? null, null);
  assert.equal(isMissingAlbum(missingAlbum), true);

  const albumCriteria = targetCriteria({ type: 'album', album: userAlbum }, folders);
  assert.equal(albumCriteria.album_id, 2);
  assert.equal(albumCriteria.missing_only ?? null, null);
  assert.equal(isMissingAlbum(userAlbum), false);
  assert.equal(isMissingAlbum(null), false);
});
