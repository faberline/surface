#!/usr/bin/env python3
"""Bind the first Surface CI attempt to PR 277 or its actual squash."""
import argparse
import json
from pathlib import Path
import subprocess
from urllib.parse import urlencode


REPO = 'faberline/surface'
GH = '/opt/homebrew/bin/gh'
PR = 277
HEAD = 'd8a1466cb2f06cef326a08dc2ba7a82aa71093dd'
BASE = 'fca0e96622d75d56705136e96a96775e043584eb'
TREE = '4f6a626fc1aea35505bc7988defcc88e39835fbd'
BRANCH = 'codex/md3-carousel-hero-controls-v0194'
MANIFEST = '18530a9a3a8a2d2ec09280f51288671112239042bac0bc8653a5bb63993bf178'
WORKFLOW = '.github/workflows/ci.yml'
EXPECTED = {
    'push': (46369968839, 141684280941, 141684280937),
    'pull_request': (46369982603, 141684325915, 141684325561),
}


def need(condition, message):
    if not condition:
        raise SystemExit(message)


def gh(endpoint):
    return json.loads(subprocess.check_output([GH, 'api', '--method', 'GET', f'repos/{REPO}/{endpoint}']))


def parents(commit):
    return [item['sha'] for item in commit['parents']]


def linked(row):
    return [(item['number'], item['head']['sha'], item['base']['sha'])
            for item in row['pull_requests']] == [(PR, HEAD, BASE)]


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('phase', choices=('push', 'pull_request', 'main'))
    parser.add_argument('out', type=Path)
    args = parser.parse_args()
    out = args.out.resolve()
    need(out.is_relative_to(Path('/tmp').resolve()) and not out.exists(), 'Use a fresh scratch path.')

    pull = gh(f'pulls/{PR}')
    head, base = pull['head'], pull['base']
    need(pull['number'] == PR and (head['sha'], head['ref'], base['sha'], base['ref'])
         == (HEAD, BRANCH, BASE, 'main') and head['repo']['full_name'] == base['repo']['full_name'] == REPO
         and pull['body'].splitlines()[:1] == ['Refs #32'], 'The exact PR changed.')
    candidate = gh(f'git/commits/{HEAD}')
    need(candidate['tree']['sha'] == TREE and parents(candidate) == [BASE], 'The candidate tree or parent changed.')
    actual_main = gh('git/ref/heads/main')['object']['sha']
    if args.phase == 'main':
        need(pull['state'] == 'closed' and pull['merged'] and actual_main == pull['merge_commit_sha']
             and actual_main != HEAD, 'The actual squash is not on main.')
        branch, event, run_head, checkout = 'main', 'push', actual_main, actual_main
    else:
        need(pull['state'] == 'open' and actual_main == BASE, 'Candidate or main moved.')
        branch, event, run_head = BRANCH, args.phase, HEAD
        checkout = pull['merge_commit_sha'] if event == 'pull_request' else HEAD
    target = gh(f'git/commits/{checkout}')
    need(target['tree']['sha'] == TREE and parents(target) == ([BASE, HEAD] if event == 'pull_request' else [BASE]),
         'The exact workflow checkout tree or ancestry differs.')

    options = urlencode({'branch': branch, 'event': event, 'head_sha': run_head, 'per_page': 100})
    inventory = gh(f'actions/workflows/ci.yml/runs?{options}')
    rows = inventory['workflow_runs']
    need(inventory['total_count'] == len(rows) <= 100, 'The full workflow run inventory is required.')
    matches = [row for row in rows if (row['head_sha'], row['head_branch'], row['event'], row['path'])
               == (run_head, branch, event, WORKFLOW) and (event != 'pull_request' or linked(row))]
    matches.sort(key=lambda row: (row['run_number'], row['created_at'], row['id']))
    need(bool(matches) and (len(matches) == 1 or matches[0]['run_number'] < matches[1]['run_number']),
         'Unable to identify the earliest exact workflow run.')
    run_id = matches[0]['id']
    first = gh(f'actions/runs/{run_id}/attempts/1')
    need((first['id'], first['run_attempt'], first['head_sha'], first['head_branch'], first['path'], first['event'])
         == (run_id, 1, run_head, branch, WORKFLOW, event)
         and (event != 'pull_request' or linked(first)), 'Original workflow metadata differs.')
    listing = gh(f'actions/runs/{run_id}/attempts/1/jobs?per_page=100')
    jobs = {job['name']: job for job in listing['jobs']}
    need(listing['total_count'] == len(listing['jobs']) == 2
         and set(jobs) == {'build-and-behavior', 'browser-e2e'}, 'Original workflow jobs differ.')
    build, browser = jobs['build-and-behavior'], jobs['browser-e2e']
    need(all((job['run_id'], job['run_attempt'], job['head_sha']) == (run_id, 1, run_head)
             for job in (build, browser)), 'Original workflow job lineage differs.')
    if args.phase in EXPECTED:
        need((run_id, build['id'], browser['id']) == EXPECTED[args.phase], 'The first run or job changed.')
    config = {
        'pr_number': PR, 'branch': branch, 'event': event, 'run_id': run_id, 'run_attempt': 1,
        'build_job_id': build['id'], 'browser_job_id': browser['id'], 'head': run_head,
        'base': BASE, 'push_parent': BASE, 'checkout': checkout, 'checkout_tree': TREE,
        'source_tree': TREE, 'source_files': 730, 'source_manifest_sha256': MANIFEST,
    }
    out.mkdir(mode=0o700)
    for name, data in [('config.json', config), ('original-run-inventory.json', inventory)]:
        (out / name).write_text(json.dumps(data, indent=2, sort_keys=True) + '\n')
    print(json.dumps({'phase': args.phase, 'run': run_id, 'attempt': 1,
                      'status': first['status'], 'conclusion': first['conclusion'],
                      'jobs': {name: job['conclusion'] for name, job in jobs.items()}}))


if __name__ == '__main__':
    main()
