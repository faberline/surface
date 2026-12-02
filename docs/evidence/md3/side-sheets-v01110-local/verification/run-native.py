#!/usr/bin/env python3
"""Run exact-pin headless Native Side Sheet Gallery evidence. Does not build."""
import argparse
import importlib.util
import json
import sys
from pathlib import Path
from types import SimpleNamespace

ROOT = Path(__file__).resolve().parents[1]
MATRIX = ROOT / 'carousel-audit/matrix'
sys.path.insert(0, str(MATRIX / 'tools'))
from gallery_transport import read_png, require
from native_runtime import digest, focus_by_tab, focused, launch, same_box
from render_helpers import capture, layout, node, settle

spec = importlib.util.spec_from_file_location('carousel_pins', MATRIX / 'matrix.py')
reference = importlib.util.module_from_spec(spec)
spec.loader.exec_module(reference)
SECTION = 'section-2'
SHOW = 'side-sheet-demo-show'
OPEN = 'sheet-demo-open'
PANEL = 'sheet-demo-panel'
LAYER = PANEL + '-layer'
CLOSE = PANEL + '-close'
CONTENT = PANEL + '-content'
LAST = 'sheet-demo-last'
MAIN = 'sheet-demo-main'
WIDE = (960, 804)
COMPACT = (320, 580)


def selected(frame, stable_id):
    item = node(frame, stable_id)
    for key in ('selected', 'checked'):
        if isinstance(item.get(key), bool):
            return item[key]
    raise RuntimeError('selection state missing: ' + stable_id)


def choose(app, frame, stable_id, want):
    if selected(frame, stable_id) != want:
        app.activate(stable_id)
        frame = settle(app)
    require(selected(frame, stable_id) == want, 'selection differs: ' + stable_id)
    return frame


def named(frame, stable_id, roles):
    item = node(frame, stable_id)
    require(item.get('role', '').lower() in roles and bool(item.get('name')),
            'missing named semantics: ' + stable_id)
    measured = layout(frame, stable_id)
    bounds = measured['bounds']
    require(bounds['width'] > 0 and bounds['height'] > 0, 'empty bounds: ' + stable_id)
    return {'id': stable_id, 'role': item['role'], 'name': item['name'],
            'bounds': bounds, 'clip': measured['clip']}


def configure(app, dark, rtl, large, presentation, style, edge):
    app.activate(SECTION)
    app.activate(SHOW)
    frame = settle(app)
    for stable_id, value in (('theme', dark), ('sheet-demo-rtl', rtl),
                             ('sheet-demo-scale', large),
                             ('sheet-demo-' + presentation, True),
                             ('sheet-demo-' + style, True),
                             ('sheet-demo-edge-' + edge, True)):
        frame = choose(app, frame, stable_id, value)
    return frame


def take(app, plan, label, frame):
    shot = capture(app, plan, label, frame=frame)
    frame_name = label + '.json'
    (plan.out / frame_name).write_text(json.dumps(frame, indent=2, ensure_ascii=False) + '\n')
    return {'screenshot': shot, 'frame': frame_name, 'focus': focused(frame)}


def set_open(app, frame):
    trace = focus_by_tab(app, OPEN)
    require(focused(app.dom()) == OPEN, 'opener did not receive keyboard focus')
    app.key('enter')
    frame = settle(app)
    require(node(frame, PANEL), 'sheet did not open')
    return trace, frame


def case_standard(args, name, presentation, edge):
    folder = args.out / name
    folder.mkdir()
    (folder / 'logs').mkdir()
    plan = SimpleNamespace(gallery=str(args.gallery), cli=str(args.cli), out=folder, logs=folder / 'logs')
    with launch(plan, name, *WIDE) as app:
        frame = configure(app, False, False, False, presentation, 'docked', edge)
        main_closed = layout(frame, MAIN)['bounds']
        _, frame = set_open(app, frame)
        panel = named(frame, PANEL, {'group'})
        layer = layout(frame, LAYER)
        bounds = panel['bounds']
        main_open = layout(frame, MAIN)['bounds']
        require(bounds['x'] >= 0 and bounds['x'] + bounds['width'] <= WIDE[0] + 1
                and bounds['y'] >= 0 and bounds['y'] + bounds['height'] <= WIDE[1] + 1,
                'standard panel is outside the viewport')
        require(bounds['width'] <= 256.5, 'panel exceeds the stock sheet width')
        edge_distance = bounds['x'] if edge == 'start' else WIDE[0] - bounds['x'] - bounds['width']
        require(abs(edge_distance) <= 1, 'docked panel did not reach its configured edge')
        if presentation == 'coplanar':
            require(abs(main_closed['width'] - main_open['width'] - bounds['width']) <= 1,
                    'coplanar layer did not reserve the sheet width in the main layout')
        else:
            require(same_box(main_closed, main_open) and same_box(main_open, main_closed),
                    'standard overlay moved or resized the main layout')
        screenshot = take(app, plan, 'open', frame)
        png_path = folder / screenshot['screenshot']['name']
        width, height, _ = read_png(png_path.read_bytes())
        require((width, height) == WIDE, 'wide capture dimensions differ')
        require(app.proc.poll() is None, 'Gallery exited during replay')
    require(app.proc.poll() is not None, 'headless Gallery survived cleanup')
    result = {'profile': name, 'viewport': list(WIDE), 'theme': 'light',
              'text_scale': 1, 'presentation': presentation, 'style': 'docked',
              'edge': edge, 'panel': panel, 'layer': layer,
              'main_closed': main_closed, 'main_open': main_open,
              'capture': screenshot, 'process_exited': True,
              'window_samples': plan.window_samples, 'window_errors': plan.window_errors}
    return result


def case_compact(args):
    name = 'compact-dark-rtl-detached-modal-200'
    folder = args.out / name
    folder.mkdir()
    (folder / 'logs').mkdir()
    plan = SimpleNamespace(gallery=str(args.gallery), cli=str(args.cli), out=folder, logs=folder / 'logs')
    with launch(plan, name, *COMPACT) as app:
        frame = configure(app, True, True, True, 'modal', 'detached', 'end')
        open_trace, frame = set_open(app, frame)
        opener = named(frame, OPEN, {'button'})
        panel = named(frame, PANEL, {'dialog'})
        close = named(frame, CLOSE, {'button'})
        require(focused(frame) == CLOSE, 'opening modal did not focus the named Close button')
        content = layout(frame, CONTENT)
        last_before = layout(frame, LAST)
        require(content['bounds']['width'] > 0 and content['clip']['height'] > 0,
                'modal content has no visible scroll area')
        require(not same_box(last_before['clip'], last_before['bounds']),
                'long modal content was not clipped before scrolling')
        require(panel['bounds']['x'] >= 0 and panel['bounds']['y'] >= 0
                and panel['bounds']['x'] + panel['bounds']['width'] <= COMPACT[0] + 1
                and panel['bounds']['y'] + panel['bounds']['height'] <= COMPACT[1] + 1,
                'detached modal does not fit viewport')
        require(abs(panel['bounds']['x'] - 16) <= 1 and abs(panel['bounds']['y'] - 16) <= 1,
                'RTL trailing detached modal did not preserve its inset')
        opened = take(app, plan, 'modal-open-clipped', frame)
        # Focus the final row with keyboard navigation. Native scrolling must bring it into view.
        focus_trace = focus_by_tab(app, LAST)
        frame = settle(app)
        last = named(frame, LAST, {'button'})
        require(same_box(last['clip'], last['bounds']), 'keyboard focus did not reveal final row')
        scrolled = take(app, plan, 'modal-final-row-focused', frame)
        require(focused(frame) == LAST, 'final row lost keyboard focus')
        app.key('escape')
        frame = settle(app)
        require(focused(frame) == OPEN, 'Escape did not restore opener focus')
        require(not any(item.get('stable_id') == PANEL for item in frame['dom']['nodes']),
                'Escape left modal mounted')
        closed = take(app, plan, 'modal-escape-closed', frame)
        require(app.proc.poll() is None, 'Gallery exited during replay')
    require(app.proc.poll() is not None, 'headless Gallery survived cleanup')
    result = {'profile': name, 'viewport': list(COMPACT), 'theme': 'dark', 'rtl': True,
              'text_scale': 2, 'presentation': 'modal', 'style': 'detached', 'edge': 'end',
              'opener': opener, 'panel': panel, 'close': close, 'content': content,
              'last_row_before_scroll': last_before, 'last_row_after_focus': last,
              'open_tab_path': open_trace, 'focus_to_last_path': focus_trace,
              'escape_focus': focused(frame), 'captures': {'open_clipped': opened,
                  'last_focused': scrolled, 'escape_closed': closed}, 'process_exited': True,
              'window_samples': plan.window_samples, 'window_errors': plan.window_errors}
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
    results = [
        case_standard(args, 'wide-light-coplanar-docked-end', 'coplanar', 'end'),
        case_standard(args, 'wide-light-overlay-docked-start', 'overlay', 'start'),
        case_standard(args, 'wide-light-overlay-docked-end', 'overlay', 'end'),
        case_compact(args),
    ]
    require(reference.check_pins(args) == pins, 'source or stock binary changed during replay')
    report = {'pins': pins, 'cases': results,
              'limits': ['headless Native input does not prove physical or trusted touch',
                         'captures prove matching Page.screenshot, CLI, and MCP bytes, not spoken screen-reader output',
                         'reduced motion is requested; timed motion needs a separate direct runtime probe',
                         'source and executable digests are checked here and must also be bound to a stock build receipt']}
    (args.out / 'report.json').write_text(json.dumps(report, indent=2, ensure_ascii=False) + '\n')
    (args.out / 'SHA256SUMS').write_text(''.join(
        f'{digest(path)}  {path.relative_to(args.out).as_posix()}\n'
        for path in sorted(args.out.rglob('*')) if path.is_file() and path.name != 'SHA256SUMS'))
    print(json.dumps({'status': 'PASS', 'profiles': len(results)}))


if __name__ == '__main__':
    main()
