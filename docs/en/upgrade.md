# Upgrade

1. **Make a backup and check it:** [Back up and restore](backup.md). It is the only way back.
2. Download the new version, and check it as in [Install](install.md).
3. Stop Nucifraga, replace the program, and look at the configuration with the new one, which starts nothing:

   ```sh
   sudo systemctl stop nucifraga
   sudo install -m 755 unpacked/nucifraga /usr/local/bin/nucifraga
   sudo -u nucifraga nucifraga check --config /etc/nucifraga/nucifraga.toml
   sudo systemctl start nucifraga
   ```

A configuration that was good for the previous version stays good.

## Go back to the previous version

A version does not read what a newer one wrote: it says so, and touches nothing. To go back, put the previous program in its
place and restore the backup that you made before upgrading, as said in [Back up and restore](backup.md). **What was done after
that backup is lost.**

## Which versions are corrected

Before 1.0, only the last one. [`SECURITY.md`](../../SECURITY.md) names it.

**When a version is withdrawn** because it has a serious failure, its page in
[the releases](https://github.com/eribertocz/nucifraga/releases) says so in its first line, with the version that corrects it,
and there is a notice in [the advisories](https://github.com/eribertocz/nucifraga/security/advisories). A published file is never
changed or deleted.

**Nucifraga does not go out to look for it,** because it connects to nothing that is not in its configuration. `ornis` reads the
notices and tells you. Without `ornis`, subscribe: in the page of the repository, **Watch**, **Custom**, **Releases** and
**Security alerts**.
