// Function: FUN_14168be70
// Entry: 14168be70
// Status: ok

void FUN_14168be70(longlong param_1,longlong param_2)

{
  longlong *plVar1;
  int iVar2;
  
  FUN_14165f040(param_1 + 0x268);
  FUN_140be68a0(*(longlong *)(*(longlong *)(param_1 + 0x118) + 0x270) + 0x1b0,0);
  iVar2 = *(int *)(param_2 + 0x10);
  plVar1 = *(longlong **)(param_2 + 8);
  if (iVar2 != 0) {
    do {
      if (*plVar1 != 0) {
        FUN_141ca4720();
      }
      plVar1 = plVar1 + 3;
      iVar2 = iVar2 + -1;
    } while (iVar2 != 0);
    plVar1 = *(longlong **)(param_2 + 8);
  }
  if (plVar1 != (longlong *)0x0) {
    FUN_141ca4720(plVar1);
  }
  return;
}


