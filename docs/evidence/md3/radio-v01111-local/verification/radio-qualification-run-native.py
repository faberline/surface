#!/usr/bin/env python3
"""Run exact-pin headless Native Radio Button evidence. Does not build."""
import argparse
import importlib.util
import json
import sys
from pathlib import Path
from types import SimpleNamespace

ROOT = Path(__file__).resolve().parent
MATRIX = ROOT / 'carousel-audit/matrix'
sys.path.insert(0, str(MATRIX / 'tools'))
from gallery_transport import require
from native_runtime import digest, focused, launch, same_box
from render_helpers import capture, layout, node, settle

spec = importlib.util.spec_from_file_location('carousel_pins', MATRIX / 'matrix.py')
reference = importlib.util.module_from_spec(spec)
spec.loader.exec_module(reference)
SHOW = 'radio-demo-show'
THEME = 'radio-demo-theme'
RTL = 'radio-demo-rtl'
LARGE = 'radio-demo-large-text'
LAYOUT = 'radio-demo-layout'
CLEAR = 'radio-demo-clear'
SCROLL = 'radio-demo-scroll'
GROUP = 'radio-demo-frequency'
DAILY = 'radio-demo-daily'
LOCKED = 'radio-demo-locked'
WEEKLY = 'radio-demo-weekly'
MONTHLY = 'radio-demo-monthly'
NAMES = {DAILY: '每天', LOCKED: '即時通知', WEEKLY: '每週一通知', MONTHLY: '每月'}
WIDE = (960, 804)
COMPACT = (320, 640)


def checked(frame, stable_id):
    item = node(frame, stable_id)
    for key in ('checked', 'selected'):
        if type(item.get(key)) is bool:
            return item[key]
    raise RuntimeError('radio checked state missing: ' + stable_id)


def select_control(app, frame, stable_id, wanted):
    if checked(frame, stable_id) != wanted:
        app.activate(stable_id)
        frame = settle(app)
    require(checked(frame, stable_id) is wanted, 'control state differs: ' + stable_id)
    return frame


def option(frame, stable_id, want_checked):
    item = node(frame, stable_id)
    require(item.get('role', '').lower() == 'radio', 'option role differs: ' + stable_id)
    require(item.get('name') == NAMES[stable_id], 'option accessible name differs: ' + stable_id)
    require(checked(frame, stable_id) is want_checked, 'checked state differs: ' + stable_id)
    disabled = item.get('disabled') is True
    require(disabled is (stable_id == LOCKED), 'disabled state differs: ' + stable_id)
    measured = layout(frame, stable_id)
    box = measured['bounds']
    require(box['width'] >= 48 and box['height'] >= 48, 'radio target below 48 dp: ' + stable_id)
    label_id = stable_id + '-label'
    label = layout(frame, label_id)['bounds']
    require(label['width'] > 0 and label['height'] > 0, 'visible label missing: ' + stable_id)
    return {'id': stable_id, 'role': item['role'], 'name': item['name'],
            'checked': want_checked, 'disabled': disabled, 'bounds': box,
            'label_bounds': label, 'clip': measured['clip']}


def verify_group(frame, selected_id):
    group = node(frame, GROUP)
    require(group.get('role', '').lower() == 'radiogroup'
            and group.get('name') == '通知頻率', 'named radio group semantics differ')
    return {'id': GROUP, 'role': group['role'], 'name': group['name'],
            'options': [option(frame, stable_id, stable_id == selected_id)
                        for stable_id in (DAILY, LOCKED, WEEKLY, MONTHLY)]}


def focus_to(app, stable_id):
    trace = []
    for _ in range(36):
        if focused(app.dom()) == stable_id:
            return trace
        app.key('tab')
        trace.append(focused(app.dom()))
        if trace[-1] == stable_id:
            return trace
    raise RuntimeError('Tab did not reach ' + stable_id + ': ' + repr(trace))


def take(app, plan, label, frame):
    shot = capture(app, plan, label, frame=frame)
    frame_name = label + '.json'
    (plan.out / frame_name).write_text(json.dumps(frame, indent=2, ensure_ascii=False) + '\n')
    return {'screenshot': shot, 'frame': frame_name, 'focus': focused(frame)}


def open_demo(app):
    frame = settle(app)
    require(node(frame, SHOW), 'Radio Gallery entry is missing from the default section')
    app.activate(SHOW)
    frame = settle(app)
    require(node(frame, GROUP), 'Radio Gallery group did not render')
    return frame


def case_wide(args):
    name = 'wide-light-ltr'
    folder = args.out / name
    folder.mkdir()
    (folder / 'logs').mkdir()
    plan = SimpleNamespace(gallery=str(args.gallery), cli=str(args.cli), out=folder,
                           logs=folder / 'logs')
    with launch(plan, name, *WIDE) as app:
        frame = open_demo(app)
        frame = select_control(app, frame, THEME, False)
        frame = select_control(app, frame, RTL, False)
        frame = select_control(app, frame, LARGE, False)
        frame = select_control(app, frame, LAYOUT, False)
        group = verify_group(frame, WEEKLY)
        clip = layout(frame, SCROLL)['clip']
        require(all(same_box(clip, entry['bounds']) for entry in group['options']),
                'wide options are clipped by the Gallery scroll region')
        focus_trace = focus_to(app, WEEKLY)
        frame = settle(app)
        require(focused(frame) == WEEKLY, 'selected option did not take keyboard focus')
        selected_capture = take(app, plan, 'wide-selected-focused', frame)

        app.key('right')
        frame = settle(app)
        monthly = verify_group(frame, MONTHLY)
        require(focused(frame) == MONTHLY, 'ArrowRight did not move focus to Monthly')
        monthly_capture = take(app, plan, 'wide-monthly-selected', frame)

        app.key('down')
        frame = settle(app)
        daily = verify_group(frame, DAILY)
        require(focused(frame) == DAILY, 'ArrowDown did not wrap to Daily')
        app.key('tab')
        frame = settle(app)
        require(focused(frame) == CLEAR, 'Tab did not leave group for Clear Selection')
        app.wire('Action.key', {'key': 'tab', 'extend': True})
        frame = settle(app)
        require(focused(frame) == DAILY, 'Shift+Tab did not return to selected radio')
        daily_capture = take(app, plan, 'wide-daily-selected', frame)

        app.key('down')
        frame = settle(app)
        skipped = verify_group(frame, WEEKLY)
        require(focused(frame) == WEEKLY, 'ArrowDown did not skip the disabled option between Daily and Weekly')
        frame = select_control(app, frame, LAYOUT, True)
        horizontal = verify_group(frame, WEEKLY)
        start, next_option = (item['bounds'] for item in horizontal['options'][:2])
        require(next_option['x'] >= start['x'] + start['width'] - 1
                and next_option['y'] < start['y'] + start['height']
                and start['y'] < next_option['y'] + next_option['height'],
                'horizontal profile did not lay out its first two options on one row')
        horizontal_capture = take(app, plan, 'wide-horizontal', frame)
        require(app.proc.poll() is None, 'Gallery exited during replay')
    require(app.proc.poll() is not None, 'headless Gallery survived cleanup')
    return {'profile': name, 'viewport': list(WIDE), 'dark': False, 'rtl': False,
            'text_scale': 1, 'layout': 'vertical', 'selected': WEEKLY,
            'group_initial': group, 'group_monthly': monthly, 'group_daily': daily,
            'group_after_disabled_skip': skipped, 'group_horizontal': horizontal,
            'tab_trace_to_checked': focus_trace, 'focus_after_shift_tab': daily_capture['focus'],
            'captures': {'selected_focused': selected_capture, 'monthly': monthly_capture,
                         'daily': daily_capture, 'horizontal': horizontal_capture}, 'process_exited': True,
            'window_samples': plan.window_samples, 'window_errors': plan.window_errors}


def case_compact(args):
    name = 'compact-dark-rtl-200'
    folder = args.out / name
    folder.mkdir()
    (folder / 'logs').mkdir()
    plan = SimpleNamespace(gallery=str(args.gallery), cli=str(args.cli), out=folder,
                           logs=folder / 'logs')
    with launch(plan, name, *COMPACT) as app:
        frame = open_demo(app)
        for stable_id, wanted in ((THEME, True), (RTL, True), (LARGE, True), (LAYOUT, False)):
            frame = select_control(app, frame, stable_id, wanted)
        require(all(checked(frame, stable_id) for stable_id in (THEME, RTL, LARGE)),
                'compact theme, direction, or text size did not apply')
        group = verify_group(frame, WEEKLY)
        clip = layout(frame, SCROLL)['clip']
        weekly = next(item for item in group['options'] if item['id'] == WEEKLY)
        require(same_box(clip, weekly['bounds']), 'selected RTL row is clipped')
        require(weekly['label_bounds']['height'] >= 96,
                'long Gallery label did not wrap at 200% text size')
        trace = focus_to(app, WEEKLY)
        frame = settle(app)
        require(focused(frame) == WEEKLY, 'checked RTL option did not receive focus')
        screenshot = take(app, plan, 'compact-selected-long-label', frame)
        require(app.proc.poll() is None, 'Gallery exited during replay')
    require(app.proc.poll() is not None, 'headless Gallery survived cleanup')
    return {'profile': name, 'viewport': list(COMPACT), 'dark': True, 'rtl': True,
            'text_scale': 2, 'layout': 'vertical', 'group': group,
            'selected_focus_trace': trace, 'arrow_focus': focused(frame),
            'captures': {'selected_long_label': screenshot},
            'process_exited': True, 'window_samples': plan.window_samples,
            'window_errors': plan.window_errors}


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
    cases = [case_wide(args), case_compact(args)]
    require(reference.check_pins(args) == pins, 'source or stock binary changed during replay')
    report = {'pins': pins, 'cases': cases,
              'limits': ['headless Native input and saved DOM do not prove physical touch or spoken screen-reader output',
                         'the report checks Native semantic DOM, not the browser accessibility tree',
                         'the headless protocol covers LTR arrow navigation; it does not independently verify RTL arrow mapping',
                         'no pointer press evidence is claimed',
                         'the horizontal capture uses the wide viewport',
                         'source and executable digests must also be bound to a separate stock build receipt']}
    (args.out / 'report.json').write_text(json.dumps(report, indent=2, ensure_ascii=False) + '\n')
    (args.out / 'SHA256SUMS').write_text(''.join(
        f'{digest(path)}  {path.relative_to(args.out).as_posix()}\n'
        for path in sorted(args.out.rglob('*')) if path.is_file() and path.name != 'SHA256SUMS'))
    print(json.dumps({'status': 'PASS', 'profiles': len(cases)}))


if __name__ == '__main__':
    main()
