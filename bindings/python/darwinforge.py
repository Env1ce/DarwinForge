import ctypes
from pathlib import Path

current_file = Path(__file__).resolve()

project_root = current_file.parent.parent.parent

dllpath = project_root / "core" / "target" / "release" / "darwinforge.dll"


_dll = ctypes.CDLL(str(dllpath))

class population:
    @staticmethod
    def init():
        _dll.population_init.argtypes = []
        _dll.population_init.restype = ctypes.c_void_p
        _dll.population_destroy.argtypes = [ctypes.c_void_p]
        _dll.population_destroy.restype = ctypes.c_int32
    @staticmethod
    def create():
        population = _dll.population_init()
        return population
    @staticmethod
    def delete(population):
        return _dll.population_destroy(population)
population.init()
pop = population.create()
print(hex(pop))
print(population.delete(pop))