export function codex({ name, displayName, plugins }) {
  return {
    name,
    interface: { displayName },
    plugins: plugins.map(({ name, version, description, path }) => ({
      name,
      version,
      description,
      source: { source: "local", path },
      policy: { installation: "AVAILABLE", authentication: "ON_INSTALL" },
      category: "Productivity",
    })),
  };
}
