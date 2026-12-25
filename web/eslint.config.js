// @ts-check
const eslint = require('@eslint/js');
const { defineConfig } = require('eslint/config');
const angular = require('angular-eslint');
const tseslint = require('typescript-eslint');

module.exports = defineConfig([
  {
    ignores: [
      'dist/',
      '.angular/',
      'playwright-report/',
      'test-results/',
      'src/app/api/',
      'src/index.html',
    ],
  },
  {
    files: ['**/*.ts'],
    extends: [
      eslint.configs.recommended,
      ...tseslint.configs.recommended,
      ...tseslint.configs.stylistic,
      ...angular.configs.tsRecommended,
    ],
    processor: angular.processInlineTemplates,
    rules: {
      // Report text must never reach the console.
      'no-console': ['error', { allow: ['error'] }],
      '@angular-eslint/component-selector': [
        'error',
        { type: 'element', prefix: ['app', 'ui'], style: 'kebab-case' },
      ],
    },
  },
  {
    files: ['**/*.html'],
    extends: [...angular.configs.templateRecommended, ...angular.configs.templateAccessibility],
    rules: {
      // Every visible text needs a translation with a stable ID (ADR 0010).
      '@angular-eslint/template/i18n': [
        'error',
        {
          checkId: true,
          checkText: true,
          checkAttributes: true,
          ignoreAttributes: [
            'aria-labelledby',
            'aria-describedby',
            'autocapitalize',
            'd',
            'data-testid',
            'fieldId',
            'preserveAspectRatio',
            'variant',
          ],
        },
      ],
    },
  },
]);
