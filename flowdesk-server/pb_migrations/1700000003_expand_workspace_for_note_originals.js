/// <reference path="../pb_data/types.d.ts" />
migrate((app) => {
  const collection = app.findCollectionByNameOrId('state');
  collection.fields.getByName('payload').max = 32 * 1024 * 1024;
  return app.save(collection);
}, (app) => {
  const collection = app.findCollectionByNameOrId('state');
  collection.fields.getByName('payload').max = 12000000;
  return app.save(collection);
});
