// Entry: 1414e0a30
// Requested addresses: 1414e0a30
// Status: ok

undefined8 * FUN_1414e0a30(longlong param_1)

{
  int iVar1;
  int iVar2;
  undefined8 uVar3;
  undefined8 *puVar4;
  undefined8 *puVar5;
  bool bVar6;
  longlong lStack_18;
  int iStack_10;
  
  if (*(longlong *)(param_1 + 0x28) != -1) {
    uVar3 = func_0x00014153d070();
    FUN_141534060(uVar3,&lStack_18);
    puVar4 = *(undefined8 **)(param_1 + 0x48);
    puVar5 = puVar4 + (longlong)*(int *)(param_1 + 0x50) * 0x10;
    if (puVar4 != puVar5) {
      iVar2 = iStack_10;
      do {
        iVar1 = *(int *)(puVar4 + 1);
        if (iVar1 == iVar2) {
          if (iVar1 < 2) goto LAB_1414e0ac3;
          iVar2 = func_0x000141c73aa0(*puVar4,lStack_18);
          bVar6 = iVar2 == 0;
          iVar2 = iStack_10;
        }
        else {
          bVar6 = iVar1 + iVar2 == 1;
        }
        if (bVar6) {
LAB_1414e0ac3:
          if (lStack_18 != 0) {
            FUN_141ca4720();
          }
          return puVar4;
        }
        puVar4 = puVar4 + 0x10;
      } while (puVar4 != puVar5);
    }
    if (lStack_18 != 0) {
      FUN_141ca4720();
    }
  }
  return (undefined8 *)0x0;
}


