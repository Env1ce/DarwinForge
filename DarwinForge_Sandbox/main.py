import pygame
import sys
import random
import ctypes
from pathlib import Path
current_file = Path(__file__).resolve()
project_root = current_file.parent.parent
dllpath = project_root / "core" / "target" / "release" / "darwinforge.dll"
df = ctypes.CDLL(str(dllpath))
"""data = [1.5, 2.0, 3.5]
output = [0 , 0 , 0]
array = (ctypes.c_double * len(data))(*data)
outarr = (ctypes.c_double * len(output))(*output)

df.df_test.argtypes = [ctypes.POINTER(ctypes.c_double), ctypes.c_size_t , ctypes.POINTER(ctypes.c_double), ctypes.c_size_t]
df.df_test.restype = None
df.df_test(array , len(data) , outarr , len(output))"""
df.population_init.argtypes = []
df.population_init.restype = ctypes.c_void_p
population = df.population_init()


population = df.population_init()
print(hex(population))





pygame.init()





















screen = pygame.display.set_mode((800 , 600))

























pygame.display.set_caption("DarwinForge Sandbox")
class World:
    def __init__(self):
        self.units = []
    def DrawUnits(self):
        for unit in self.units:
            unit.draw()
    def MoveUnits(self , actions):
        for i , unit in enumerate(self.units):
            unit.get_action(actions[i])
            unit.move()
    def CreateUnit(self):
        self.units.append(Unit())
class Unit:
    def __init__(self):
        self.pos = pygame.Vector2(0, 0)
        self.speed = 10
        self.inputs = [0 , 0 , 0 , 0]
    def get_action(self , actions):
        self.inputs = [0 , 0 , 0 , 0]
        i = actions.index(max(actions))
        if max(actions) == 0:
            return
        self.inputs[i] = 1
    def move(self ,):
        direction = pygame.Vector2(0, 0)
        if self.inputs[0]:
            direction.x -= 1
        if self.inputs[1]:
            direction.y -= 1
        if self.inputs[2]:
            direction.x += 1
        if self.inputs[3]:
            direction.y += 1
        self.pos += direction * self.speed
    def draw(self):pygame.draw.circle(screen , (255 ,255 , 0) , self.pos , 15)
world = World()
for i in range(100):
    world.CreateUnit()

clock = pygame.time.Clock()
actions = []
current_file = Path(__file__).resolve()
print(current_file)
while False:
    screen.fill((0 , 0 , 0))
    actions.clear()
    for i in range(100):
        a = []
        for i in range(4):
            a.append(random.uniform(-1.0 , 1.0))
        actions.append(a)
    world.MoveUnits(actions)
    world.DrawUnits()
    pygame.display.update()
    clock.tick(60)