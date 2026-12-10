# Recipe Front — WPX front-page demo

A public-facing WPX plugin: a `recipe-grid` Gutenberg block fed by a
table model, a reusable `recipe_card` component, public REST listing,
and frontend CSS. Built to be opened in a browser.

## Try it

```sh
wpx build .
wpx package .        # dist/recipe-front.zip
```

1. Install the zip in wp-admin (or copy `dist/recipe-front/` into
   `wp-content/plugins/`), then activate it.
2. Add a few recipes (wp-admin REST clients, the generated
   `assets/api/client.ts`, or wp-cli `eval` with `rest_do_request`).
3. Create a page, insert the **Recipe Grid** block, publish, and
   (optionally) set it as the static front page under
   **Settings → Reading**.
