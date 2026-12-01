# Update, back up and recover a display

## Update the host and plugins

1. Save or discard pending edits in every editor tab.
2. Open **Device → Updates → Check for updates**. Read the release notes.
3. Choose **Update all** to update compatible installed plugins and the host. For one package, select its release and choose **Update**.
4. Confirm the restart. Leave the Pi powered. Each plugin must pass its health check before the next update starts. The host updates last.
5. Wait for the editor to reconnect. Check the installed versions and open **On display**.

A failed update can leave earlier packages successfully updated. Read the failed step. Correct the cause and check again. The supervisor has its own upgrade procedure. Follow the version's operator guide when release notes call for it.

## Back up a managed installation

The following example uses the standard installation directory. The backup includes account credentials, source settings, saved designs, plugin slots and the display state. Store it privately. Use enough free space for the whole installation.

```sh
umask 077
backup="$HOME/paperphase-backup-$(date +%Y%m%d-%H%M%S).tar.gz"
sudo systemctl stop paperphase.service
result=0
sudo tar -C /opt -czf - paperphase > "$backup" || result=$?
sudo systemctl start paperphase.service
test "$result" -eq 0 && tar -tzf "$backup" >/dev/null
```

Check the restarted service with `systemctl is-active paperphase.service`. Copy the backup to private storage on another device. For a replacement Pi, recreate the service account and groups. Restore the complete installation with its service stopped. Check ownership for the service account and restore the service unit before starting it.

## Diagnose an unavailable editor

| Symptom | Check |
| --- | --- |
| The browser cannot connect | Use the Pi's LAN address and port 8080. Check the service and its log over SSH. |
| The editor shows old data | Check the source's last successful fetch, credentials and provider cooldown. |
| The panel still shows the previous layout | Compare **Draft** and **On display**. Check quiet hours, screen status and the HAT model. |
| An installation fails | Read the update error. Check free space and the supervisor status before trying again. |

```sh
systemctl status paperphase.service --no-pager
journalctl -u paperphase.service -n 60 --no-pager
df -h /opt/paperphase
sudo -u paperphase /opt/paperphase/bootstrap/paperphase-update-agent status \
  --installation /opt/paperphase/installation.json
```

The supervisor serves local help at `http://your-pi.local:8082/help/updates` while it runs, including during a host restart. If status reports **Recovery needed**, follow the SSH recovery section. Keep the existing backup and failed slot until recovery succeeds.

[Supervisor replacement, rollback and storage commands](https://github.com/Odd-Orbit-Software/Paperphase/blob/RELEASE_TAG/docs/usage/release-updates.md)
