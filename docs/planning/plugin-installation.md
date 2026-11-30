# Install and uninstall plugins from the editor

The owner wants to install and uninstall plugins from the Paperphase repository
and other repositories before work starts on GPIO buttons. The owner confirmed
that the current Pi lacks the QR plugin, making it the first physical test of
installation on an existing device. Foundation.11 implements the editor and
supervisor flow. See the [implemented design](../design/plugin-management.md)
and [operator guide](../usage/release-updates.md#install-or-uninstall-a-plugin).
The owner requested that this publication leave the live Pi untouched.
Before foundation.11 the updater could replace a signed package for a registered
target. On an older Pi, adding QR manually requires a runtime binding and an
updater target. See the [QR registration procedure](../usage/qr-code.md).

## Owner flow

1. Open **Device → Plugins → Add plugin**. Show the official catalog by
   default, including which plugins are already installed. Offer **Add GitHub
   repository** for a public repository URL or `owner/repo`. Support multiple
   plugin IDs per repository and honor the existing experimental release
   preference.
2. Select a plugin. Show its purpose, version, repository, publisher, host
   compatibility and requested access. QR should say it works offline. A
   network plugin should identify the services or user-configured addresses
   it needs and the credentials it may use.
3. Confirm **Install** and follow the existing progress view through restart.
   Offer **Add data source** on success. Future releases appear under
   **Device → Updates**, including **Update all**.
4. Choose **Uninstall** on an installed plugin. Before confirmation, list
   affected sources, layout components and saved designs. Keep their settings
   and placements by default. Mark affected sources and components as
   unavailable while the plugin is absent. Offer **Reinstall** from the
   original publisher; show the same access review as a first install.

## Proposed implementation

- Publish a small versioned catalog that maps connector IDs to descriptions
  and releases. Repositories can use the same format as Paperphase. Use the
  catalog for discovery only. Bind the connector identity, release, host ABI,
  compatibility and requested capabilities to signed installation metadata.
  Keep existing update packages and registered installations working.
- Use the existing Paperphase public key for official packages. For an
  external publisher, show its fingerprint and require the owner to verify
  it against a separately obtained fingerprint before first trust. Scope
  approval to that repository and plugin. An existing connector ID keeps its
  original publisher. Changes of key or increases in access need a separate
  review. The host translates supported capabilities into bounded runtime
  grants and rejects unsupported requests.
- Extend the supervisor to install a new target. Stage and verify the Wasm
  package first, then activate its slot, runtime binding and updater
  registration in one recoverable transaction. Verify that the runtime
  loaded the expected connector ID before marking it installed. On failure
  restore the previous registry, bindings and active slots, including after
  a power interruption. Keep existing sources, settings and secrets intact.
- Check the supervisor protocol before offering installation. Existing Pi
  supervisors live outside the host update slot. Include a migration path for
  older supervisors and retain the existing update path during migration.
  Apply the same protocol check to uninstall.
- Handle uninstall through the supervisor's transaction and recovery path.
  Quiesce work for that connector, remove its runtime binding and updater
  target, and verify after restart that it is absent. Handle plugins installed
  from a bootstrap baseline as well as downloaded slots; removing a downloaded
  slot alone could reactivate the baseline. Release unused managed package
  files after health approval. Retain the package and registration needed
  to roll back an interrupted or failed uninstall.
- While absent, exclude the plugin from new source creation, fetch scheduling
  and Update all. Keep dormant source settings and secrets scoped to their
  original repository, publisher and connector ID. On a compatible reinstall,
  restore the same source IDs so existing designs can resolve their references.
  Keep the host application outside the list of removable plugins.

## Delivery order

1. Exercise install, uninstall, reinstall and independent update in a managed
   simulator with QR initially absent. Cover unused and in-use plugins,
   bootstrap and downloaded plugins, concurrent Update all, restart during
   removal and failed health checks. Verify recovery leaves the registry,
   runtime and updater in agreement.
2. Install from a second repository with a different signing key using the
   same UI. Exercise duplicate IDs, wrong signatures, incompatible hosts,
   denied permissions, interrupted installs and rollback. Verify that an
   ordinary Update all cannot silently expand granted access.
3. Use the owner's current Pi, with QR absent, for the physical acceptance
   test. Install QR from the official catalog, add a test text QR source and
   place it on a test page. Uninstall QR through the UI and check that the
   source is marked unavailable, the page is preserved, and Update all leaves
   QR absent. Reinstall it and verify that the same source and placement
   render the original QR without re-entry. Confirm it is eligible for
   independent updates again. Run this cycle before GPIO work.
