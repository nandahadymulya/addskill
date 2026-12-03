export function claude({ name, owner, description, plugins }) {
  return {
    name,
    owner: { name: owner },
    description,
    plugins: plugins.map(({ name, version, description, path }) => ({
      name,
      version,
      description,
      source: path,
    })),
  };
}
