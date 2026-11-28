"""G129 cooperative transaction boundary; no authority. .dlw"""
import os, fcntl, stat, time
from contextlib import contextmanager

@contextmanager
def transaction(root, expected_identity, timeout=2.0):
    if not isinstance(timeout,(int,float)) or not 0<=timeout<=30: raise ValueError('timeout')
    fd=os.open(root,os.O_RDONLY|os.O_DIRECTORY|os.O_NOFOLLOW)
    try:
        st=os.fstat(fd)
        if (st.st_dev,st.st_ino)!=expected_identity: raise ValueError('root identity')
        deadline=time.monotonic()+timeout
        while True:
            try: fcntl.flock(fd,fcntl.LOCK_EX|fcntl.LOCK_NB); break
            except BlockingIOError:
                if time.monotonic()>=deadline: raise TimeoutError('transaction busy')
                time.sleep(0.01)
        yield {'identity':expected_identity,'authority':'HOLD'}
    finally: os.close(fd)

def execute(root,identity,preflight,prepare,timeout=2.0):
    with transaction(root,identity,timeout):
        observed=preflight()
        candidate=prepare(observed)
        return dict(observation=observed,candidate=candidate,authority='HOLD')
