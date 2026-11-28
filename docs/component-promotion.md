# App-first component development

Corpora UI is the shared UI library; GPUI Kit supplies missing primitives.
Existing Ely controls remain during migration.

1. **Prototype in this app.** Use existing Corpora UI and Kit components. Keep
   routing, services and business rules in the app, and validate the new UI in
   its real screen before generalizing it.
2. **Accept the behavior.** Record the user's accepted appearance and states;
   verify keyboard/accessibility, hover, loading/disabled behavior, both themes
   and layout/motion as applicable.
3. **Promote to Corpora UI.** Extract reusable presentation and interaction into
   its atoms, composed or blocks module. Add a gallery example and focused tests.
   Use the library's `gpui/COMPONENT-PROMOTION.md` and `gpui/PUBLISHING.md` runbooks.
4. **Release the package.** Complete the library review and package checks, then
   publish the authorized version through its GPUI crate workflow. Confirm the
   version is downloadable before changing the app's production dependency.
5. **Replace the prototype.** Update the exact `corpora_design` workspace version
   and lockfile, consume the published API, and delete the temporary renderer
   and local library override. Run this app's quality gates, rebuild, and check
   the same screen and interactions live.

Record the library version, component API, deleted prototype, automated checks
and native results in the change report. Keep full-glass renderer pins stable
unless the new component requires a verified renderer update. A local override
is only a development check; the final app must resolve Corpora UI from the
registry. No automatic release is triggered just by accepting a prototype.

See [integration notes](corpora-ui-integration.md) for the current dependency
alias, renderer setup and Kit compatibility boundaries.
