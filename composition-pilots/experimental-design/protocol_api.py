# The earlier VM already imports a module named transfer.
from grading import *
import importlib.util
spec=importlib.util.spec_from_file_location('heldout_protocol',HERE/'transfer.py')
protocol=importlib.util.module_from_spec(spec)
spec.loader.exec_module(protocol)
fixture,target,seal,TASKS=protocol.fixture,protocol.target,protocol.seal,protocol.TASKS
