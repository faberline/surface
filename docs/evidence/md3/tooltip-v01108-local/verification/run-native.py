#!/usr/bin/env python3
"""Pinned stock Tooltip Gallery replay; no Browser or timed motion claim."""
import argparse
import importlib.util
import json
import sys
import time
from pathlib import Path
from types import SimpleNamespace

ROOT = Path(__file__).resolve().parents[1]
MATRIX = ROOT / 'carousel-audit/matrix'
sys.path.insert(0, str(MATRIX / 'tools'))
from gallery_transport import require
from native_runtime import digest, focus_by_tab, focused, launch
from render_helpers import capture, find, layout, node, settle

spec = importlib.util.spec_from_file_location('carousel_pins', MATRIX / 'matrix.py')
reference = importlib.util.module_from_spec(spec)
spec.loader.exec_module(reference)
PLAIN, RICH = 'tooltip-demo-plain', 'tooltip-demo-rich'
PP, RP = 'tooltip-demo-plain-popup', 'tooltip-demo-rich-popup'
ACTION, BODY, STATUS = 'tooltip-demo-action', 'tooltip-demo-body-action', 'tooltip-demo-status'
PROFILES = {
    'wide-light': {'viewport': (960, 804), 'dark': False, 'rtl': False, 'large': False},
    'compact-dark-rtl-200': {'viewport': (320, 960), 'dark': True, 'rtl': True, 'large': True},
}

def wait(app, predicate, message):
    deadline = time.monotonic() + 8
    while time.monotonic() < deadline:
        frame = app.dom()
        if predicate(frame):
            return frame
        time.sleep(.04)
    raise RuntimeError(message)

def exists(frame, stable_id):
    return find(frame, stable_id)[1] is not None

def choose(app, frame, stable_id, wanted):
    def selected(snapshot):
        item = node(snapshot, stable_id)
        for key in ('selected', 'checked'):
            if type(item.get(key)) is bool:
                return item[key]
        raise RuntimeError('selection missing: ' + stable_id)
    if selected(frame) != wanted:
        app.activate(stable_id)
        frame = settle(app)
    require(selected(frame) == wanted, 'selection differs: ' + stable_id)
    return frame

def named(frame, stable_id, roles):
    item = node(frame, stable_id)
    require(item.get('role', '').lower() in roles and item.get('name'), 'semantics differ: ' + stable_id)
    measured = layout(frame, stable_id)
    require(measured['bounds']['width'] > 0 and measured['bounds']['height'] > 0, 'empty bounds: ' + stable_id)
    return {'id': stable_id, 'name': item['name'], 'role': item['role'], **measured}

def take(app, plan, label, frame):
    shot = capture(app, plan, label, frame=frame)
    (plan.out / (label + '.json')).write_text(json.dumps(frame, indent=2, ensure_ascii=False) + '\n')
    return {'shot': shot, 'frame': label + '.json', 'focused': focused(frame)}

def tab_to(app, stable_id):
    trace = focus_by_tab(app, stable_id)
    return trace, wait(app, lambda frame: focused(frame) == stable_id, 'focus missing: ' + stable_id)

def status(frame):
    value = node(frame, STATUS).get('text')
    require(isinstance(value, str), 'status text missing')
    return value

def case(args, label, profile):
    folder = args.out / label
    folder.mkdir()
    (folder / 'logs').mkdir()
    plan = SimpleNamespace(gallery=str(args.gallery), cli=str(args.cli), out=folder, logs=folder / 'logs')
    with launch(plan, label, *profile['viewport']) as app:
        app.activate('section-2')
        settle(app)
        app.activate('tooltip-demo-show')
        frame = settle(app)
        for stable_id, wanted in (('theme', profile['dark']), ('tooltip-demo-rtl', profile['rtl']),
                                  ('tooltip-demo-scale', profile['large']), ('tooltip-demo-persistent', True)):
            frame = choose(app, frame, stable_id, wanted)
        plain_trace, frame = tab_to(app, PLAIN)
        frame = wait(app, lambda f: exists(f, PP), 'plain popup did not open')
        plain = named(frame, PP, {'tooltip'})
        plain_owner = named(frame, PLAIN, {'button'})
        require(focused(frame) == PLAIN, 'plain popup moved focus')
        plain_shot = take(app, plan, 'plain', frame)
        rich_trace, frame = tab_to(app, RICH)
        app.key('enter')
        frame = wait(app, lambda f: exists(f, RP) and exists(f, ACTION), 'rich popup did not open')
        rich = named(frame, RP, {'dialog'})
        action = named(frame, ACTION, {'button'})
        require(focused(frame) == RICH, 'rich owner lost focus')
        rich_shot = take(app, plan, 'persistent-rich', frame)
        # This is keyboard navigation outside the popup, not outside pointer input.
        body_trace, frame = tab_to(app, BODY)
        require(exists(frame, RP) and exists(frame, ACTION), 'popup disappeared when focus left')
        before = status(frame)
        app.key('enter')
        frame = wait(app, lambda f: status(f) != before, 'underlying action did not run')
        require(exists(frame, RP) and focused(frame) == BODY, 'persistent popup or body focus lost')
        after = status(frame)
        require(before == '複製 0 次，選項 0 次，查看 0 次' and after == '複製 0 次，選項 0 次，查看 1 次', 'body action count differs')
        outside_shot = take(app, plan, 'focus-outside', frame)
        action_trace, frame = tab_to(app, ACTION)
        require(exists(frame, RP), 'popup missing on action return')
        app.key('escape')
        frame = wait(app, lambda f: not exists(f, RP) and focused(f) == RICH, 'Escape focus restoration differs')
        escape_shot = take(app, plan, 'escape-dismissed', frame)
        require(status(frame) == after, 'Escape triggered an action')
        app.key('enter')
        frame = wait(app, lambda f: exists(f, RP) and exists(f, ACTION), 'popup did not reopen')
        action_again_trace, frame = tab_to(app, ACTION)
        app.key('enter')
        frame = wait(app, lambda f: not exists(f, RP) and focused(f) == RICH, 'action focus restoration differs')
        require(status(frame) == '複製 0 次，選項 1 次，查看 1 次', 'rich action count differs')
        action_shot = take(app, plan, 'action-dismissed', frame)
        require(app.proc.poll() is None, 'Gallery exited')
        result = {'profile': label, 'viewport': list(profile['viewport']), 'dark': profile['dark'],
                  'rtl': profile['rtl'], 'text_scale': 2 if profile['large'] else 1,
                  'plain': plain, 'plain_owner': plain_owner, 'rich': rich, 'rich_action': action,
                  'tab_paths': {'plain': plain_trace, 'rich': rich_trace, 'body': body_trace,
                                'action': action_trace, 'action_again': action_again_trace},
                  'status_before': before, 'status_after_body': after, 'status_after_action': status(frame),
                  'captures': {'plain': plain_shot, 'rich': rich_shot, 'focus_outside': outside_shot,
                               'escape': escape_shot, 'action': action_shot}}
    require(app.proc.poll() is not None, 'headless Gallery survived cleanup')
    result['process_exited'] = True
    result['window_samples'] = plan.window_samples
    result['window_errors'] = plan.window_errors
    return result

def main():
    parser = argparse.ArgumentParser(description=__doc__)
    for key in ('source', 'source-manifest', 'gallery', 'cli', 'out'):
        parser.add_argument('--' + key, type=Path, required=True)
    for key in ('commit', 'tree', 'parent', 'manifest-sha256', 'gallery-sha256', 'cli-sha256'):
        parser.add_argument('--' + key, required=True)
    args = parser.parse_args()
    for key in ('source', 'source_manifest', 'gallery', 'cli'):
        setattr(args, key, getattr(args, key).resolve(strict=True))
    args.out = args.out.resolve()
    require(not args.out.exists(), 'output already exists')
    pins = reference.check_pins(args)
    args.out.mkdir(mode=0o700, parents=False)
    cases = [case(args, name, profile) for name, profile in PROFILES.items()]
    require(reference.check_pins(args) == pins, 'source or binary changed')
    report = {'pins': pins, 'cases': cases,
              'limits': ['stock headless Gallery requests Reduce Motion; timing needs separate direct Metal',
                         'saved DOM and keyboard input do not prove physical touch or spoken screen-reader output',
                         'outside pointer input is not exercised by this protocol path',
                         'caret and viewport flip are not asserted',
                         'source and binary digests require a separate build receipt']}
    (args.out / 'report.json').write_text(json.dumps(report, indent=2, ensure_ascii=False) + '\n')
    (args.out / 'SHA256SUMS').write_text(''.join(
        f'{digest(f)}  {f.relative_to(args.out).as_posix()}\n'
        for f in sorted(args.out.rglob('*')) if f.is_file() and f.name != 'SHA256SUMS'))
    print(json.dumps({'status': 'PASS', 'profiles': len(cases)}))

if __name__ == '__main__':
    main()
