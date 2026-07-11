/** @type {import('dependency-cruiser').IConfiguration} */
module.exports = {
  forbidden: [
    {
      name: 'no-circular',
      severity: 'error',
      comment: 'Circular dependencies are not allowed',
      from: {},
      to: { circular: true },
    },
    {
      name: 'no-orphans',
      severity: 'warn',
      comment: 'Orphan files should be removed or integrated',
      from: { orphan: true },
      to: {},
    },
  ],
  options: {
    doNotFollow: {
      dependencyTypes: ['npm', 'npm-dev', 'npm-optional', 'npm-peer'],
    },
    tsConfig: {
      fileName: 'tsconfig.json',
    },
    exclude: {
      path: ['node_modules', 'target', 'dist', 'graphify-out'],
    },
    progress: { type: 'performance-log' },
    reporterOptions: {
      dot: {
        collapsePattern: 'node_modules/[^/]+',
      },
    },
  },
};
