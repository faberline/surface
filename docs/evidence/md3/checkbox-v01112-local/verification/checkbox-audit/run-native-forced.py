#!/usr/bin/env python3
"""Replay Checkbox Forced Colors with exact injected Gallery palettes.

This checks Native headless rendering and semantics. It does not change host
settings or prove live operating-system palette delivery or spoken output.
"""
import argparse
import importlib.util
import json
import signal
import sys
from pathlib import Path
from types import SimpleNamespace

ROOT = Path(__file__).resolve().parents[1]
RECEIPTS = ROOT / 'receipts'
MATRIX = ROOT / 'carousel-audit/matrix'
sys.path.insert(0, str(MATRIX / 'tools'))
from gallery_transport import metadata, png_payload, read_png, require
from native_runtime import digest, focused, launch
from render_helpers import ink_sample, layout, node, settle

spec = importlib.util.spec_from_file_location('carousel_pins', MATRIX / 'matrix.py')
reference = importlib.util.module_from_spec(spec)
spec.loader.exec_module(reference)

native_spec = importlib.util.spec_from_file_location(
    'checkbox_native', ROOT / 'checkbox-qualification-run-native.py')
checkbox_native = importlib.util.module_from_spec(native_spec)
native_spec.loader.exec_module(checkbox_native)

SHOW = 'checkbox-demo-show'
THEME = 'checkbox-demo-theme'
RTL = 'checkbox-demo-rtl'
LARGE = 'checkbox-demo-large-text'
ALL = 'checkbox-demo-all'
NOTES = 'checkbox-demo-notes'
ATTACHMENTS = 'checkbox-demo-attachments'
LOCKED = 'checkbox-demo-locked'
CONSENT = 'checkbox-demo-consent'
ERRORS_SHOW = 'checkbox-demo-errors-show'
ERRORS = {
    'checkbox-error-unchecked': ('未選取錯誤', 'unchecked',
                                 'checkbox-error-unchecked-hint', '請確認未選取項目。'),
    'checkbox-error-checked': ('已選取錯誤', 'checked',
                               'checkbox-error-checked-hint', '請確認已選取項目。'),
    'checkbox-error-mixed': ('部分選取錯誤', 'mixed',
                             'checkbox-error-mixed-hint', '請確認部分選取項目。'),
}
WIDE = (960, 804)
COMPACT = (320, 960)
CANVAS = {'background': [248, 247, 250, 255], 'foreground': [28, 23, 38, 255]}
GRAY_TEXT = [119, 56, 71, 255]
SELECTED_ITEM = {'background': [106, 50, 142, 255],
                 'foreground': [255, 250, 255, 255]}
PALETTES = {
    'field-pair': {
        'canvas': CANVAS,
        'button': {'background': [92, 35, 45, 255], 'foreground': [255, 232, 216, 255]},
        'selected_item': None,
        'disabled_text': GRAY_TEXT,
    },
    'radio-selected-pair': {
        'canvas': CANVAS,
        'button': {'background': [92, 35, 45, 255], 'foreground': [255, 232, 216, 255]},
        'selected_item': SELECTED_ITEM,
        'disabled_text': GRAY_TEXT,
    },
}
EXPECTED_NAMES = {
    ALL: '同步全部', NOTES: '筆記', ATTACHMENTS: '附件',
    LOCKED: '已鎖定的專案', CONSENT: '允許在行動網路上同步大型附件',
}
BASE_VALUES = {ALL: 'mixed', NOTES: 'checked', ATTACHMENTS: 'unchecked',
               LOCKED: 'mixed', CONSENT: 'unchecked'}
HELP_ID = 'checkbox-demo-error-hint'
HELP_TEXT = '請勾選後再繼續。'


def rgba(value):
    return list(value) if isinstance(value, (list, tuple)) else value


def focus_to(app, target):
    trace = []
    for _ in range(36):
        frame = app.dom()
        if focused(frame) == target:
            return frame, trace
        app.key('tab')
        frame = settle(app)
        trace.append(focused(frame))
    raise RuntimeError('Tab did not reach ' + target + ': ' + repr(trace))


def set_control(app, stable_id, wanted):
    item = node(app.dom(), stable_id)
    value = item.get('selected')
    require(type(value) is bool, 'setting state missing: ' + stable_id)
    if value is not wanted:
        app.activate(stable_id)
        frame = settle(app)
    else:
        frame = app.dom()
    require(node(frame, stable_id).get('selected') is wanted,
            'setting did not reach requested state: ' + stable_id)
    return frame


def open_demo(app, compact):
    frame = settle(app)
    app.activate(SHOW)
    frame = settle(app)
    if compact:
        for stable_id, wanted in ((THEME, True), (RTL, True), (LARGE, True)):
            frame = set_control(app, stable_id, wanted)
    return frame


def write_frame(folder, title, frame):
    name = title + '.json'
    (folder / name).write_text(json.dumps(frame, indent=2, ensure_ascii=False) + '\n')
    return name


def capture_raw(app, plan, title, frame):
    """Save all three PNG transports before parity checks run."""
    frame_name = write_frame(plan.out, title, frame)
    width = int(frame['layout']['viewport']['width'])
    height = int(frame['layout']['viewport']['height'])
    request = {'scale': 1, 'max_side': max(width, height)}
    cli_path = plan.out / (title + '.png')
    cli_result = app.cli(['page', 'screenshot', '--scale', '1', '--max-side',
                          str(request['max_side']), '--out', cli_path])
    page_result = app.wire('Page.screenshot', request)
    mcp_bytes, mcp_meta, _ = app.mcp(request)
    page_bytes = png_payload(page_result)
    page_path = plan.out / (title + '-page.png')
    mcp_path = plan.out / (title + '-mcp.png')
    page_path.write_bytes(page_bytes)
    mcp_path.write_bytes(mcp_bytes)
    return {
        'name': cli_path.name,
        'paths': {'CLI': cli_path.name, 'Page.screenshot': page_path.name,
                  'MCP': mcp_path.name},
        'metadata': {'CLI': metadata(cli_result), 'Page.screenshot': metadata(page_result),
                     'MCP': mcp_meta},
        'sha256': {'CLI': digest(cli_path), 'Page.screenshot': digest(page_path),
                   'MCP': digest(mcp_path)},
        'frame': frame_name,
    }


def pixel(rows, x, y):
    x, y = int(x), int(y)
    if not (0 <= y < len(rows) and 0 <= x < len(rows[y]) // 4):
        raise ValueError('pixel sample outside image')
    start = x * 4
    return list(rows[y][start:start + 4])


def box_paint(frame, rows, stable_id, *, variant, state, error=False, disabled=False):
    box = layout(frame, stable_id + '-box')['bounds']
    style = node(frame, stable_id + '-box')['style']
    label_style = node(frame, stable_id + '-label')['style']
    mark = layout(frame, stable_id + '-mark')['bounds']
    expected_fill = None
    expected_mark = None
    if disabled:
        expected_fill = GRAY_TEXT
        expected_mark = CANVAS['background']
    elif error:
        # Forced Theme maps error/on-error to Canvas foreground/background.
        expected_fill = CANVAS['foreground'] if state != 'unchecked' else [0, 0, 0, 0]
        expected_mark = CANVAS['background']
    elif state != 'unchecked':
        selected = PALETTES[variant]['selected_item']
        expected_fill = (selected['background'] if selected is not None
                         else CANVAS['foreground'])
        expected_mark = (selected['foreground'] if selected is not None
                         else CANVAS['background'])
    else:
        expected_fill = [0, 0, 0, 0]

    # The inner upper-left square avoids the rounded corners and vector mark.
    fill_sample = pixel(rows, box['x'] + 3, box['y'] + 3)
    outline_sample = None
    if state == 'unchecked':
        # The midpoint avoids the rounded corners and samples the 2 dp edge.
        outline_sample = pixel(rows, box['x'] + box['width'] / 2, box['y'] + 1)
    mark_pixels = 0
    if expected_mark is not None and state != 'unchecked':
        left = max(0, int(box['x'] + 2))
        right = min(len(rows[0]) // 4, int(box['x'] + box['width'] - 2))
        top = max(0, int(box['y'] + 2))
        bottom = min(len(rows), int(box['y'] + box['height'] - 2))
        mark_pixels = sum(pixel(rows, x, y) == expected_mark
                          for y in range(top, bottom) for x in range(left, right))
    return {
        'id': stable_id, 'state': state, 'error': error, 'disabled': disabled,
        'bounds': box, 'mark_bounds': mark,
        'style_background': rgba(style.get('background')),
        'style_border_color': rgba(style.get('border_color')),
        'style_border_width': style.get('border_width'),
        'style_label_foreground': rgba(label_style.get('foreground')),
        'expected_fill': expected_fill, 'expected_mark': expected_mark,
        'fill_sample_xy': [box['x'] + 3, box['y'] + 3],
        'fill_sample_rgba': fill_sample,
        'outline_sample_xy': ([box['x'] + box['width'] / 2, box['y'] + 1]
                              if outline_sample is not None else None),
        'outline_sample_rgba': outline_sample,
        'mark_exact_pixels': mark_pixels,
    }


def paint_diagnostics(records, variant):
    diagnostics = {'variant': variant, 'captures': {}}
    for record in records:
        frame = record['frame_object']
        image_path = record['folder'] / record['capture']['name']
        width, height, rows = read_png(image_path.read_bytes())
        selected_ids = [ALL, NOTES, ATTACHMENTS, LOCKED, CONSENT]
        if record['kind'] == 'errors':
            selected_ids = [record['error_id']]
        paints = {}
        for stable_id in selected_ids:
            state = record['states'][stable_id]
            paints[stable_id] = box_paint(
                frame, rows, stable_id, variant=variant, state=state,
                error=(stable_id == CONSENT or record['kind'] == 'errors'),
                disabled=stable_id == LOCKED,
            )
        help_id = (HELP_ID if record['kind'] == 'base' else ERRORS[record['error_id']][2])
        help_probe = None
        if record['kind'] == 'errors' or CONSENT in selected_ids:
            help_node = node(frame, help_id)
            help_probe = {
                'id': help_id,
                'text': help_node.get('text'),
                'foreground': rgba(help_node.get('style', {}).get('foreground')),
                'ink': ink_sample(frame, rows, help_id),
            }
        diagnostics['captures'][record['capture']['name']] = {
            'viewport': [width, height], 'kind': record['kind'], 'paint': paints,
            'help': help_probe,
        }
    return diagnostics


def validate_capture(folder, capture, frame):
    payloads = {key: (folder / path).read_bytes()
                for key, path in capture['paths'].items()}
    require(payloads['CLI'] == payloads['Page.screenshot'] == payloads['MCP'],
            'PNG transport bytes differ: ' + capture['name'])
    metadata_rows = capture['metadata']
    require(metadata_rows['CLI'] == metadata_rows['Page.screenshot'] == metadata_rows['MCP'],
            'PNG transport metadata differs: ' + capture['name'])
    width, height, _ = read_png(payloads['CLI'])
    viewport = frame['layout']['viewport']
    require((width, height) == (int(viewport['width']), int(viewport['height'])),
            'PNG size differs from Native viewport: ' + capture['name'])
    return {'name': capture['name'], 'width': width, 'height': height,
            'sha256': capture['sha256'], 'transport_pngs': capture['paths'],
            'transport_metadata': metadata_rows}


def validate_frame(frame, *, compact, states, title):
    for stable_id, value in states.items():
        name = EXPECTED_NAMES.get(stable_id)
        if stable_id in ERRORS:
            name, value, hint_id, hint_text = ERRORS[stable_id]
            checkbox_native.checkbox(
                frame, stable_id, name=name, value=value, invalid=True,
                described_by=hint_id, description_text=hint_text,
            )
        else:
            checkbox_native.checkbox(
                frame, stable_id, name=name, value=value,
                disabled=(stable_id == LOCKED),
                invalid=(stable_id == CONSENT),
                described_by=HELP_ID if stable_id == CONSENT else None,
                description_text=HELP_TEXT if stable_id == CONSENT else None,
                require_wrap=compact and stable_id == CONSENT,
            )
    if title in ('mixed-focused', 'space-checked'):
        require(focused(frame) == ALL, 'parent focus changed during keyboard action')


def validate_paint(diagnostics, variant):
    selected = PALETTES[variant]['selected_item']
    for capture_name, result in diagnostics['captures'].items():
        for stable_id, paint in result['paint'].items():
            state = paint['state']
            if stable_id == LOCKED:
                require(paint['style_background'] == GRAY_TEXT
                        and paint['style_label_foreground'] == GRAY_TEXT
                        and paint['fill_sample_rgba'] == GRAY_TEXT,
                        'disabled mixed box or label does not use GrayText')
                require(paint['mark_exact_pixels'] >= 4,
                        'disabled mixed dash is missing from the box')
            elif paint['error']:
                expected = (CANVAS['foreground'] if state != 'unchecked'
                            else [0, 0, 0, 0])
                require(paint['style_background'] == expected,
                        'error box did not use Forced Theme Canvas color')
                if state == 'unchecked':
                    require(paint['style_border_color'] == CANVAS['foreground'],
                            'unchecked error outline does not use Canvas foreground')
                    require(paint['outline_sample_rgba'] == CANVAS['foreground'],
                            'unchecked error outline pixels do not use Canvas foreground')
                if state != 'unchecked':
                    require(paint['mark_exact_pixels'] >= 4,
                            'error checkbox mark is missing')
            elif state != 'unchecked':
                expected_fill = (selected['background'] if selected
                                 else CANVAS['foreground'])
                expected_mark = (selected['foreground'] if selected
                                 else CANVAS['background'])
                require(paint['style_background'] == expected_fill
                        and paint['fill_sample_rgba'] == expected_fill,
                        'selected checkbox fill differs from injected palette')
                require(paint['mark_exact_pixels'] >= 4,
                        'selected checkbox mark is missing')
                require(paint['expected_mark'] == expected_mark,
                        'selected checkbox mark expectation differs')
            else:
                require(paint['fill_sample_rgba'] == CANVAS['background'],
                        'unchecked checkbox interior is not transparent on Canvas')
                require(paint['style_border_color'] == CANVAS['foreground'],
                        'unchecked outline does not use Canvas foreground')
                require(paint['outline_sample_rgba'] == CANVAS['foreground'],
                        'unchecked outline pixels do not use Canvas foreground')
    for result in diagnostics['captures'].values():
        help_probe = result['help']
        if help_probe is not None:
            require(help_probe['foreground'] == CANVAS['foreground']
                    and help_probe['ink']['ink_pixels'] >= 16,
                    'visible help does not use Canvas foreground ink')


def case(args, variant, profile, viewport, compact):
    name = profile + '-' + variant
    folder = args.out / name
    folder.mkdir()
    logs = folder / 'logs'
    logs.mkdir()
    plan = SimpleNamespace(gallery=str(args.gallery), cli=str(args.cli), out=folder, logs=logs,
                           native_args=('--forced-colors', variant))
    records = []
    error_navigation = None
    with launch(plan, name, *viewport) as app:
        frame = open_demo(app, compact)
        frame, _ = focus_to(app, ALL)
        mixed_states = dict(BASE_VALUES)
        capture = capture_raw(app, plan, 'mixed-focused', frame)
        records.append({'kind': 'base', 'capture': capture, 'frame_object': frame,
                        'folder': folder, 'states': mixed_states})

        app.key('space')
        checked_frame = settle(app)
        checked_states = {ALL: 'checked', NOTES: 'checked', ATTACHMENTS: 'checked',
                          LOCKED: 'mixed', CONSENT: 'unchecked'}
        capture = capture_raw(app, plan, 'space-checked', checked_frame)
        records.append({'kind': 'base', 'capture': capture, 'frame_object': checked_frame,
                        'folder': folder, 'states': checked_states})

        show_trace = []
        error_records = []
        try:
            _, show_trace = focus_to(app, ERRORS_SHOW)
            app.key('enter')
            settle(app)
        except Exception as error:
            error_navigation = f'{ERRORS_SHOW}: {type(error).__name__}: {error}'
        for stable_id, (_, value, _, _) in ERRORS.items():
            if error_navigation is not None:
                break
            try:
                frame, trace = focus_to(app, stable_id)
            except Exception as error:
                error_navigation = f'{stable_id}: {type(error).__name__}: {error}'
                break
            capture = capture_raw(app, plan, stable_id, frame)
            record = {'kind': 'errors', 'capture': capture, 'frame_object': frame,
                      'folder': folder, 'states': {stable_id: value}, 'error_id': stable_id,
                      'focus_trace': trace}
            records.append(record)
            error_records.append(record)
        require(app.proc.poll() is None, 'headless Gallery exited during capture')

        # Save paint probes before launch performs its window-cleanup checks.
        diagnostics = paint_diagnostics(records, variant)
        (folder / 'raw-paint-diagnostics-before-assertions.json').write_text(
            json.dumps(diagnostics, indent=2, ensure_ascii=False) + '\n')

    exit_status = app.proc.poll()

    # Save complete run metadata before any evidence assertions.
    raw_index = {
        'profile': profile, 'variant': variant, 'show_errors_focus_trace': show_trace,
        'error_navigation': error_navigation,
        'captures': [{'name': r['capture']['name'], 'frame': r['capture']['frame'],
                      'focus': focused(r['frame_object'])} for r in records],
        'process_exit_status': exit_status,
        'window_samples': plan.window_samples, 'window_errors': plan.window_errors,
    }
    (folder / 'raw-replay-before-assertions.json').write_text(
        json.dumps(raw_index, indent=2, ensure_ascii=False) + '\n')

    for record in records:
        validate_capture(folder, record['capture'], record['frame_object'])
    validate_frame(records[0]['frame_object'], compact=compact, states=mixed_states,
                   title='mixed-focused')
    validate_frame(records[1]['frame_object'], compact=compact, states=checked_states,
                   title='space-checked')
    require(focused(records[0]['frame_object']) == ALL
            and focused(records[1]['frame_object']) == ALL,
            'parent focus did not remain on the mixed/checked row')
    for record in error_records:
        validate_frame(record['frame_object'], compact=compact, states=record['states'],
                       title=record['error_id'])
        require(focused(record['frame_object']) == record['error_id'],
                'error checkbox did not receive native Tab focus')
    validate_paint(diagnostics, variant)
    require(exit_status in (0, -signal.SIGTERM), 'headless Gallery cleanup exit differs')
    require(not plan.window_errors, 'Native window observer failed')
    require(plan.window_samples and all(sample == 0 for sample in plan.window_samples),
            'headless Gallery created a visible window')
    case_status = 'UNKNOWN' if error_navigation is not None else 'PASS'
    return {
        'status': case_status,
        'profile': profile, 'viewport': list(viewport),
        'dark_rtl_200': compact, 'variant': variant,
        'injected_palette': PALETTES[variant],
        'captures': [validate_capture(folder, r['capture'], r['frame_object'])
                     for r in records],
        'paint': diagnostics, 'focus_to_error_button': show_trace,
        'process_exit_status': exit_status, 'process_exited': True,
        'error_navigation': error_navigation,
        'window_samples': plan.window_samples, 'window_errors': plan.window_errors,
        'raw_index': 'raw-replay-before-assertions.json',
        'raw_diagnostics': 'raw-paint-diagnostics-before-assertions.json',
    }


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
    require(args.out.parent == RECEIPTS and args.out.name.startswith('checkbox-native-forced-')
            and not args.out.exists(), 'output must be a fresh Checkbox child of durable receipts')
    pins = reference.check_pins(args)
    args.out.mkdir(mode=0o700, parents=False)
    profiles = []
    for variant in ('field-pair', 'radio-selected-pair'):
        profiles.append(case(args, variant, 'wide-light-ltr', WIDE, False))
        profiles.append(case(args, variant, 'compact-dark-rtl-200', COMPACT, True))
    require(reference.check_pins(args) == pins, 'source or stock binaries changed during replay')
    report = {
        'status': ('PASS' if all(row['status'] == 'PASS' for row in profiles)
                   else 'PARTIAL'),
        'pins': pins, 'profiles': profiles,
        'scope': 'Native headless Checkbox rendering with explicitly injected synthetic Forced Colors.',
        'limits': [
            'Injected palettes test component color mapping, not operating-system delivery.',
            'Native DOM and visible help do not prove spoken screen-reader output.',
            'This protocol uses keyboard input; it does not prove pointer or physical touch input.',
            'Browser Forced Colors evidence is separate and uses Chromium media emulation.',
            'The field-pair profile omits SelectedItem and expects Canvas foreground fallback.',
            'The radio-selected-pair profile supplies the declared synthetic SelectedItem pair.',
        ],
    }
    (args.out / 'report.json').write_text(json.dumps(report, indent=2, ensure_ascii=False) + '\n')
    files = sorted(path for path in args.out.rglob('*') if path.is_file()
                   and path.name != 'SHA256SUMS')
    (args.out / 'SHA256SUMS').write_text(''.join(
        f'{digest(path)}  {path.relative_to(args.out).as_posix()}\n' for path in files))
    print(json.dumps({'status': report['status'], 'profiles': len(profiles),
                      'captures': sum(len(row['captures']) for row in profiles)}))


if __name__ == '__main__':
    main()
