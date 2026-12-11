import ctypes
import random
from pathlib import Path

current_file = Path(__file__).resolve()

project_root = current_file.parent.parent.parent

dllpath = project_root / "core" / "target" / "release" / "darwinforge.dll"


df = ctypes.CDLL(str(dllpath))

class population:
    @staticmethod
    def init():
        df.population_init.argtypes = []
        df.population_init.restype = ctypes.c_void_p
        population = df.population_init()
        return population
    @staticmethod
    def delete(population):
        df.population_destroy.argtypes = [ctypes.c_void_p]
        df.population_destroy.restype = ctypes.c_int32
        return df.population_destroy(population)

pop = population.init()
print(hex(pop))
print(population.delete(None))