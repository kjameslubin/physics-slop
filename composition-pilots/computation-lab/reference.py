"""An independent reference used by the verifier and as a performance baseline."""
from time import perf_counter
import sqlite3

SQL="""SELECT b.file
       FROM events AS a JOIN events AS b ON b.rev = a.rev
       WHERE a.file = ? AND b.file <> a.file
       GROUP BY b.file
       ORDER BY count(*) DESC, b.file ASC
       LIMIT 5"""

class Teacher:
    def __init__(self,rows):
        self.db=sqlite3.connect(':memory:')
        self.db.execute('CREATE TABLE events(folder INTEGER,rev INTEGER,file INTEGER,kind INTEGER)')
        self.db.executemany('INSERT INTO events VALUES(?,?,?,?)',rows)
        self.db.commit()
        t=perf_counter()
        self.db.execute('CREATE INDEX by_file ON events(file,rev)')
        self.db.execute('CREATE INDEX by_rev ON events(rev,file)')
        self.ms_index=(perf_counter()-t)*1000
    def run(self,q):
        return tuple(v for v, in self.db.execute(SQL,(q,)))
