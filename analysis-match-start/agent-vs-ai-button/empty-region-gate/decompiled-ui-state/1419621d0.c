// Entry: 1419621d0
// Requested addresses: 1419621d0
// Status: ok

void FUN_1419621d0(longlong param_1)

{
  longlong lVar1;
  undefined8 uVar2;
  longlong *plVar3;
  int iVar4;
  undefined1 auStack_18 [16];
  
  *(bool *)(param_1 + 0x340) = *(char *)(param_1 + 0x340) == '\0';
  lVar1 = FUN_14153d080();
  if (lVar1 != 0) {
    uVar2 = FUN_141534060(lVar1,auStack_18);
    FUN_14194ba40(0x145d75170,*(undefined1 *)(param_1 + 0x340),uVar2);
  }
  plVar3 = *(longlong **)(param_1 + 0x330);
  for (iVar4 = *(int *)(param_1 + 0x338); iVar4 != 0; iVar4 = iVar4 + -1) {
    if (*plVar3 != 0) {
      FUN_141ca4720();
    }
    plVar3 = plVar3 + 2;
  }
  *(undefined4 *)(param_1 + 0x338) = 0;
  if (*(int *)(param_1 + 0x33c) != 0) {
    FUN_140813b30(param_1 + 0x330,0);
  }
  if (*(char *)(param_1 + 0x340) == '\0') {
    (**(code **)(**(longlong **)(param_1 + 0x308) + 0x280))(*(longlong **)(param_1 + 0x308),1);
  }
  return;
}


