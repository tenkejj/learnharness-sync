"""Fail-closed v1 release gate; owner-only validation selects prerelease status."""
import json
from pathlib import Path
import sys

VERSION = json.loads((Path(__file__).resolve().parent.parent / 'package.json').read_text())['version']
REQUIRED = {'production_writer_exclusion_verified', 'learnharness_schema_adapter_verified',
            'linux_native_install_verified', 'native_quic_two_process_verified',
            'asset_redistribution_rights_confirmed', 'public_release_authorized',
            'production_crash_recovery_verified', 'dependency_security_review_verified',
            'dependency_redistribution_verified', 'provider_flow_automated_verified',
            'existing_user_import_verified', 'physical_alpha_validation_documented',
            'oauth_browser_bridge_guard_verified', 'managed_deletion_safety_verified',
            'packaged_automatic_apply_readback_verified', 'linux_upgrade_verified',
            'release_artifact_integrity_verified',
            'in_app_conflict_resolution_verified',
            'aur_package_recipe_verified'}
OUTSTANDING = {'two_physical_devices_verified', 'managed_compositor_close_verified',
               'provider_authentication_verified', 'full_automatic_two_device_verified',
               'nested_record_tombstones_verified', 'qualified_version_migration_verified',
               'signed_in_app_sync_updater_verified'}

def failures(gates):
    if not isinstance(gates, dict) or set(gates) != REQUIRED | OUTSTANDING | {'version'}:
        return ['invalid or incomplete release gate schema']
    if gates['version'] != VERSION:
        return ['release version does not match the release target']
    if any(type(gates[key]) is not bool for key in REQUIRED | OUTSTANDING):
        return ['release gate values must be booleans']
    return sorted(key for key in REQUIRED if gates[key] is not True)


def must_be_prerelease(gates):
    if failures(gates):
        raise ValueError('Required v1 release gates have not passed')
    return any(gates[key] is False for key in OUTSTANDING)


def main():
    root = Path(__file__).resolve().parent.parent
    try:
        failed = failures(json.loads((root / '.github/release-gates.json').read_text()))
    except (OSError, ValueError):
        failed = ['release gate file unavailable']
    if failed:
        print('PUBLIC RELEASE BLOCKED: ' + ', '.join(failed))
        return 1
    gates = json.loads((root / '.github/release-gates.json').read_text())
    status = 'prerelease required' if must_be_prerelease(gates) else 'stable eligible'
    print(f'Declared release gates satisfied; {status}. Independent evidence still applies.')
    return 0

if __name__ == '__main__':
    sys.exit(main())
