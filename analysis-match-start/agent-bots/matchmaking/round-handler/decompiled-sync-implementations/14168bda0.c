// Function: FUN_14168bda0
// Entry: 14168bda0
// Status: ok

void FUN_14168bda0(longlong param_1,undefined8 *param_2)

{
  undefined8 *puVar1;
  longlong *plVar2;
  int iVar3;
  
  puVar1 = (undefined8 *)(param_1 + 0x2f0);
  if (puVar1 != param_2) {
    plVar2 = (longlong *)*puVar1;
    for (iVar3 = *(int *)(param_1 + 0x2f8); iVar3 != 0; iVar3 = iVar3 + -1) {
      if (plVar2[3] != 0) {
        FUN_141ca4720();
      }
      if (*plVar2 != 0) {
        FUN_141ca4720();
      }
      plVar2 = plVar2 + 5;
    }
    FUN_141659cb0(puVar1,*param_2,*(undefined4 *)(param_2 + 1),*(undefined4 *)(param_1 + 0x2fc),0);
  }
  FUN_140be68a0(*(longlong *)(*(longlong *)(param_1 + 0x118) + 0x270) + 0x200,0);
  iVar3 = *(int *)(param_2 + 1);
  plVar2 = (longlong *)*param_2;
  if (iVar3 != 0) {
    do {
      if (plVar2[3] != 0) {
        FUN_141ca4720();
      }
      if (*plVar2 != 0) {
        FUN_141ca4720();
      }
      plVar2 = plVar2 + 5;
      iVar3 = iVar3 + -1;
    } while (iVar3 != 0);
    plVar2 = (longlong *)*param_2;
  }
  if (plVar2 != (longlong *)0x0) {
    FUN_141ca4720(plVar2);
  }
  return;
}


