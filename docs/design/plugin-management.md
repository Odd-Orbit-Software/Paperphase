# Plugin installation and removal

The operator owns the baseline installation and binding files.
The supervisor saves plugin changes and executable slots in one generation of `active.json`.
Each plugin record contains its repository, publisher keys, connector ID, installation contract and installed flag.
At startup the host applies the records to its baseline inventory.
Uninstalling a baseline plugin keeps its original files. The plugin stays uninstalled after restart.

Discovery lists the official host-supported connectors and matches them with
public GitHub release assets. The official repository can add new portable
contracts to its root catalog without a host release. Its catalog key is pinned
in the host. External repository catalogs supply descriptions
for review. A short-lived in-memory offer identifies the reviewed repository,
key, contract, release and channel. External installations also require the
expected public-key fingerprint. Packages carry a signed manifest with hashes
of their Wasm and any connector contract. The host checks the downloaded
contract against the offer and the supervisor repeats the check at activation.
Existing official packages use the host's built-in grants. External grants
support offline execution or a single fixed HTTPS endpoint. The host owns the
runtime limits. Update all keeps the approved contract and never reinstalls a
removed target. A changed contract or signing key fails verification.

The job directory contains the requested install or uninstall operation.
After display acknowledgement, the supervisor backs up state, switches the
registration and slot together, and checks the new child's transaction, PID
and loaded connector IDs. The new child must report the expected plugin
presence throughout health probation. Rollback restores the prior registry,
slots and data. A successful switch can then retire the previous managed slot.

The private connector catalog retains dormant definitions so saved settings
can still be validated and redacted. The public source picker and fetch
scheduler use loaded bindings. Uninstall preserves connection IDs, secrets,
designs and layout bindings. Cached plugin data is excluded from rendering
until reinstall. The update agent advertises plugin management support to its
child at launch. The editor links to supervisor upgrade instructions on older
installations.

The installed list and catalog use the Device panel's header and content
insets. Wide screens place actions beside each plugin. At 850 pixels and
below, actions move underneath and the repository field takes its own row.
Long URLs and publisher keys wrap within the plugin details.
