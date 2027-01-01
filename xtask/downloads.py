"""Brings what a machine of the CI downloads and runs, and compares it with `architecture/downloads.toml` before opening it
(TEC-3.7). At the root: python3 xtask/downloads.py <what>...

It is not a command of `cargo xtask` because the first thing that it brings is the compiler of `xtask`."""
import hashlib,os,pathlib,platform,re,subprocess,sys,tarfile,tempfile,tomllib,urllib.request

ROOT=pathlib.Path(__file__).resolve().parent.parent
SERVER='https://static.rust-lang.org'
SYSTEMS={('Linux','x86_64'):'linux-x86-64',('Linux','aarch64'):'linux-arm64',('Darwin','arm64'):'macos-arm64',
         ('Darwin','x86_64'):'macos-x86-64',('Windows','AMD64'):'windows-x86-64'}
SECONDS=60

def bring(one,here,folder):
    """The file of this platform, already compared. Nothing else in this program opens what it did not give."""
    file=one['files'].get(here) or one['files'].get('any')
    if not file: sys.exit(f'{one["name"]} {one["version"]}: architecture/downloads.toml has no file of it for {here}')
    address=file['address']
    # The compiler keeps the folders of its server, which are those that rustup looks for.
    path=folder/(address.removeprefix(SERVER+'/') if address.startswith(SERVER) else address.rsplit('/',1)[1])
    path.parent.mkdir(parents=True,exist_ok=True)
    sum=hashlib.sha256()
    with urllib.request.urlopen(address,timeout=SECONDS) as answer, open(path,'wb') as out:
        while part:=answer.read(1<<20): sum.update(part); out.write(part)
    if sum.hexdigest()!=file['sha256']:
        path.unlink()
        sys.exit(f'{one["name"]} {one["version"]}: the SHA-256 of {address} is {sum.hexdigest()}, and architecture/downloads.toml has {file["sha256"]}')
    print(f'{one["name"]} {one["version"]}: its SHA-256 is the one kept, {file["sha256"]}',flush=True)
    return address,file['sha256'],path

def run(*command,**environment):
    ended=subprocess.run([str(word) for word in command],cwd=ROOT,env={**os.environ,**environment})
    if ended.returncode: sys.exit(f'{command[0]}: it ended with {ended.returncode}')

def compiler(brought,folder):
    """A server of rustup in this folder, that has only what was compared. Its manifest is made with the values kept, and with
    them rustup compares again."""
    version=tomllib.loads((ROOT/'rust-toolchain.toml').read_text())['toolchain']['channel']
    parts={}
    for one,(address,sum,path) in brought:
        target=path.name.removeprefix(f'{one["name"].removesuffix("-preview")}-{version}-').removesuffix('.tar.xz')
        parts.setdefault(one['name'],{})[target]=(address,sum)
    (host,)=parts['rustc']
    file=lambda address,sum: f'available = true\nurl = "{address}"\nhash = "{sum}"\nxz_url = "{address}"\nxz_hash = "{sum}"\n'
    day=re.search(r'/dist/([0-9-]+)/',next(iter(parts['rustc'].values()))[0])[1]
    text=f'manifest-version = "2"\ndate = "{day}"\n'
    for name,targets in parts.items():
        text+=f'[pkg.{name}]\nversion = "{version}"\n'
        for target,values in targets.items(): text+=f'[pkg.{name}.target.{target}]\n{file(*values)}'
    whole=[(name,target) for name,targets in parts.items() for target in targets]
    listed=','.join(f'{{pkg = "{name}", target = "{target}"}}' for name,target in whole)
    # rustup asks for a package of everything, which it does not take when there are components.
    text+=f'[pkg.rust]\nversion = "{version}"\n[pkg.rust.target.{host}]\n{file(*parts["rustc"][host])}components = [{listed}]\n'
    names={name:name.removesuffix('-preview') for name in parts}
    text+=''.join(f'[renames.{short}]\nto = "{name}"\n' for name,short in names.items() if name!=short)
    text+='[profiles]\nminimal = ["cargo", "rust-std", "rustc"]\n'
    manifest=folder/'dist'/f'channel-rust-{version}.toml'
    manifest.write_bytes(text.encode())
    pathlib.Path(f'{manifest}.sha256').write_text(f'{hashlib.sha256(text.encode()).hexdigest()}  {manifest.name}\n')
    asked=[word for short in names.values() if short not in ('cargo','rust-std','rustc') for word in ('--component',short)]
    asked+=[word for target in parts['rust-std'] if target!=host for word in ('--target',target)]
    # Without this, rustup would also bring a newer one of itself.
    run('rustup','toolchain','install',version,'--no-self-update','--profile','minimal',*asked,RUSTUP_DIST_SERVER=folder.as_uri())

def packages(brought,folder):
    """`pip` compares each one again, and refuses any that is not here."""
    asked=folder/'requirements.txt'
    asked.write_text(''.join(f'{one["name"]} @ {path.as_uri()} --hash=sha256:{sum}\n' for one,(_,sum,path) in brought))
    run(sys.executable,'-m','pip','install','--quiet','--no-index','--require-hashes','--requirement',asked)

def unpack(brought,folder):
    ((_,(_,_,path)),)=brought
    with tarfile.open(path) as archive: archive.extractall(folder,filter='data')

def crate(brought,folder):
    """What it is built with is fixed by the `Cargo.lock` that it brings inside."""
    unpack(brought,folder/'source')
    (source,)=(folder/'source').iterdir()
    run('cargo','install','--locked','--path',source)

def checker(brought,_):
    (ROOT/'checker').mkdir()
    unpack(brought,ROOT/'checker')

INSTALLS={'compiler':compiler,'jsonschema':packages,'cargo-deny':crate,'ornis-delivery':checker}

def main(asked):
    here=SYSTEMS.get((platform.system(),platform.machine()),f'{platform.system()} {platform.machine()}')
    downloads=tomllib.loads((ROOT/'architecture/downloads.toml').read_text(encoding='utf-8'))['download']
    # The targets of the compiler are installed with it.
    if 'musl' in asked and 'compiler' not in asked: sys.exit('`musl` goes with `compiler`')
    for what in asked:
        if what not in INSTALLS and what!='musl': sys.exit(f'there is no `{what}`. There are: {", ".join(INSTALLS)}, musl')
    for what in asked:
        if what=='musl': continue
        wanted=('compiler','musl') if what=='compiler' and 'musl' in asked else (what,)
        with tempfile.TemporaryDirectory(ignore_cleanup_errors=True) as folder:
            folder=pathlib.Path(folder)
            INSTALLS[what]([(one,bring(one,here,folder)) for one in downloads if one['for'] in wanted],folder)

if __name__=='__main__':
    main(sys.argv[1:] or sys.exit(__doc__))
