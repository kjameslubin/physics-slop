"""Local OS adapter. Yield one record at a time, including dot and dot-dot."""
import ctypes as c, os, tempfile, sys, subprocess
from pathlib import Path
from functools import lru_cache

@lru_cache(maxsize=1)
def adapter():
    with tempfile.TemporaryDirectory() as d:
        binary=Path(d)/'reader.so'
        flags=['-dynamiclib'] if sys.platform=='darwin' else ['-shared']
        subprocess.run(['cc','-O2','-fPIC',*flags,'-x','c','-','-o',str(binary)],
                       input=Path(__file__).with_name('reader.c').read_bytes(),check=True)
        lib=c.CDLL(str(binary),use_errno=True)
    lib.start_dir.argtypes=[c.c_char_p];lib.start_dir.restype=c.c_void_p
    lib.end_dir.argtypes=[c.c_void_p];lib.end_dir.restype=c.c_int
    lib.record.argtypes=[c.c_void_p,c.c_char_p,c.c_size_t,c.POINTER(c.c_int64)]
    lib.record.restype=c.c_int
    return lib

def stream(path):
    lib=adapter()
    handle=lib.start_dir(os.fsencode(path))
    if not handle:raise OSError(c.get_errno(),os.strerror(c.get_errno()))
    name=c.create_string_buffer(4096)
    meta=(c.c_int64*4)()
    try:
        while True:
            status=lib.record(handle,name,len(name),meta)
            if status<0:raise OSError(c.get_errno(),os.strerror(c.get_errno()))
            if not status:return
            yield (name.value,*meta)
    finally:lib.end_dir(handle)
