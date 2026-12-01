type Installed = {
  id: string; name: string; repository: string; installed: boolean; version: string | null; sources: string[];
  components: string[];
  designs: string[]
};
type Inventory = {
  managed: boolean; supported: boolean; plugins: Installed[]
};
type Offer = {
  id: string; name: string; description: string; repository: string; access: string; tag: string | null;
  installed: boolean;
  lookup_error?: string | null;
  official: boolean;
  fingerprint: string;
  review: string
};
type Hooks = {
  api: <T>(path: string, options?: RequestInit) => Promise<T>;
  confirm: (title: string, message: string, action: string) => Promise<boolean>;
  blocked: () => boolean;
  progress: () => void;
  source: (id: string) => void;
  experimental: () => boolean;
  setExperimental: (value: boolean) => void;
};
const official = 'Odd-Orbit-Software/Paperphase';
function element<K extends keyof HTMLElementTagNameMap>(tag: K, text = '', className = '') {
  const node = document.createElement(tag);
  node.textContent = text;
  node.className = className;
  return node;
}
function action(text: string, click: () => void, disabled = false) {
  const node = element('button', text);
  node.type = 'button';
  node.disabled = disabled;
  node.onclick = click;
  return node;
}
function post(payload: unknown): RequestInit {
  return {method: 'POST', headers: {'Content-Type': 'application/json'}, body: JSON.stringify(payload)};
}

export class PluginPanel {
  private state?: Inventory;
  private offers?: Offer[];
  private browsing = false;
  private returnPlugin = '';
  private repo = official;
  private busy = false;
  private error = '';
  constructor(private root: HTMLElement, private hooks: Hooks) {}
  async open() {
    this.error = '';
    try {
      this.state = await this.hooks.api<Inventory>('/api/plugins');
    } catch (error) {
      this.error = String(error);
    }
    this.render();
  }
  private async run(task: () => Promise<void>) {
    if (this.busy) return;
    this.busy = true;
    this.error = '';
    this.render();
    try {
      await task();
    } catch (error) {
      this.error = error instanceof Error ? error.message : String(error);
    } finally {
      this.busy = false;
      this.render();
    }
  }
  private browse(repo: string, plugin = '') {
    if (!this.browsing) this.returnPlugin = plugin;
    this.repo = repo;
    this.browsing = true;
    this.offers = undefined;
    void this.run(async () => {
      const result = await this.hooks.api<{plugins: Offer[]}>(
          '/api/plugins/catalog', post({repository: repo, experimental: this.hooks.experimental()}));
      this.offers = result.plugins;
    }).then(() => {
      if (this.browsing && !this.root.closest('[hidden]')) this.root.querySelector<HTMLInputElement>('.plugin-search input')?.focus();
    });
  }
  private async install(offer: Offer, fingerprint: string) {
    if (this.busy || this.hooks.blocked()) return;
    if (!await this.hooks.confirm(
            'Install ' + offer.name + '?',
            offer.repository + ' · ' + offer.tag + ' · ' + offer.access + '. Paperphase will restart.',
            'Install'))
      return;
    await this.run(async () => {
      await this.hooks.api('/api/plugins/install', post({review: offer.review, fingerprint}));
      this.browsing = false;
      this.offers = undefined;
      this.hooks.progress();
    });
  }
  private async remove(plugin: Installed) {
    if (this.busy || this.hooks.blocked()) return;
    const impacts =
        [['Sources', plugin.sources], ['Components', plugin.components], ['Saved designs', plugin.designs]] as
        const;
    const summary = impacts.filter(([, items]) => items.length)
                        .map(([label, items]) => label + ': ' + items.join(', '))
                        .join('\n');
    if (!await this.hooks.confirm(
            'Uninstall ' + plugin.name + '?',
            (summary || 'No sources or designs use this plugin.') +
                '\nSettings and placements are kept for reinstall. Paperphase will restart.',
            'Uninstall'))
      return;
    await this.run(async () => {
      await this.hooks.api('/api/plugins/uninstall', post({target: plugin.id}));
      this.hooks.progress();
    });
  }
  render() {
    this.root.replaceChildren();
    const state = this.state;
    const header = element('header', '', 'updates-heading');
    header.append(element('h2', this.browsing ? 'Add plugin' : 'Plugins'));
    const body = element('div', '', 'plugin-body');
    this.root.append(header, body);
    if (this.error) {
      const msg = element('p', this.error, 'notice error');
      msg.setAttribute('role', 'alert');
      body.append(msg);
    }
    if (!state) {
      body.append(
          this.error ? action('Try again', () => void this.open()) : element('p', 'Loading plugins…'));
      return;
    }
    if (!state.managed || !state.supported) {
      body.append(element(
          'p',
          state.managed ? 'Upgrade the update supervisor on this Pi to install or uninstall plugins.' :
                          'Set up the update supervisor to manage plugins on this device.'));
      const link = element('a', 'Supervisor setup and upgrade instructions');
      link.href = '/help/updates';
      link.target = '_blank';
      link.rel = 'noopener';
      body.append(link);
      return;
    }
    const blocked = this.busy || this.hooks.blocked();
    if (this.hooks.blocked())
      body.append(element(
          'p', 'Finish the current update or save or discard your draft before changing plugins.',
          'update-advisory'));
    if (!this.browsing) {
      const add = action('Add plugin', () => this.browse(official));
      add.className = 'primary';
      header.append(add);
      for (const plugin of state.plugins) {
        const row = element('section', '', 'plugin-row');
        const info = element('div', '', 'plugin-info');
        info.append(element('h3', plugin.name), element('p', plugin.repository + ' · ' +
            (plugin.installed ? (plugin.version || 'Installed with device') : 'Uninstalled'), 'subtle'));
        const actions = element('div', '', 'plugin-actions');
        if (plugin.installed) {
          const remove = action('Uninstall', () => void this.remove(plugin), blocked);
          remove.className = 'quiet danger';
          actions.append(action('Add data source', () => this.hooks.source(plugin.id), blocked), remove);
        } else {
          const reinstall = action('Reinstall', () => this.browse(plugin.repository, plugin.id), blocked);
          reinstall.dataset.plugin = plugin.id;
          actions.append(reinstall);
        }
        row.append(info, actions);
        body.append(row);
      }
      return;
    }
    header.append(action('Installed plugins', () => {
      this.browsing = false;
      this.error = '';
      void this.open().then(() => {
        if (this.root.closest('[hidden]')) return;
        const origin = this.returnPlugin ? `[data-plugin="${CSS.escape(this.returnPlugin)}"]` : 'header button';
        this.root.querySelector<HTMLButtonElement>(origin)?.focus();
      });
    }, this.busy));
    const form = element('form', '', 'plugin-search');
    const label = element('label');
    label.append(element('span', 'GitHub repository'));
    const input = element('input');
    input.value = this.repo;
    input.required = true;
    input.disabled = this.busy;
    input.placeholder = 'owner/repository';
    input.oninput = () => {
      this.repo = input.value;
    };
    label.append(input);
    const exp = element('label', 'Include experimental releases', 'check');
    const check = element('input');
    check.type = 'checkbox';
    check.checked = this.hooks.experimental();
    check.disabled = this.busy;
    exp.prepend(check);
    check.onchange = () => {
      this.hooks.setExperimental(check.checked);
      this.browse(input.value.trim());
    };
    const search = element('button', this.busy ? 'Loading…' : 'Check repository');
    search.disabled = this.busy;
    form.append(label, exp, search);
    form.onsubmit = e => {
      e.preventDefault();
      this.browse(input.value.trim());
    };
    body.append(form);
    if (this.offers?.length === 0)
      body.append(element('p', 'No compatible plugins found in this repository.'));
    for (const offer of this.offers ?? []) {
      const row = element('section', '', 'plugin-row');
      const info = element('div', '', 'plugin-info');
      info.append(element('h3', offer.name), element('p', offer.description),
          element('p', offer.repository + ' · ' + (offer.lookup_error ? 'Release check failed' : (offer.tag ?? 'No release on this channel')), 'subtle'),
          element('p', offer.access, 'plugin-permissions'));
      if (offer.lookup_error) info.append(element('p', offer.lookup_error + ' Use Check repository to retry.', 'notice error'));
      const actions = element('div', '', 'plugin-actions');
      row.append(info, actions);
      body.append(row);
      if (offer.installed) {
        actions.append(element('span', 'Installed', 'plugin-status'));
        continue;
      }
      let key: HTMLInputElement|undefined;
      const install = action(
          'Install', () => void this.install(offer, key?.value ?? ''),
          blocked || !offer.tag || !offer.official);
      if (!offer.official) {
        const fingerprint = element('p', 'Publisher SHA-256 fingerprint ');
        fingerprint.append(element('code', offer.fingerprint));
        info.append(fingerprint);
        const trust = element('label', 'Enter the fingerprint obtained separately from the publisher');
        key = element('input');
        key.autocomplete = 'off';
        key.spellcheck = false;
        const mismatch = element('small', 'Fingerprint does not match the publisher. Check the value and try again.', 'field-error');
        mismatch.hidden = true;
        mismatch.id = 'fingerprint-error-' + offer.id;
        mismatch.setAttribute('role', 'status');
        key.setAttribute('aria-describedby', mismatch.id);
        key.oninput = () => {
          const value = key!.value.trim().toLowerCase();
          const invalid = value.length >= offer.fingerprint.length && value !== offer.fingerprint;
          mismatch.hidden = !invalid;
          key!.setAttribute('aria-invalid', String(invalid));
          install.disabled = blocked || !offer.tag || value !== offer.fingerprint;
        };
        trust.append(key, mismatch);
        info.append(trust);
      }
      install.className = 'primary';
      actions.append(install);
    }
  }
}
