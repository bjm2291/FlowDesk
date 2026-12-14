/// <reference path="../pb_data/types.d.ts" />
migrate((app) => {
  const collection = app.findCollectionByNameOrId('state');
  if (!collection.fields.getByName('updated')) {
    collection.fields.add(new AutodateField({ name: 'updated', onCreate: true, onUpdate: true }));
    return app.save(collection);
  }
});
