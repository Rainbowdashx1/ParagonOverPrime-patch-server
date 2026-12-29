// Entry: 1419b3f40
// Requested addresses: 1419b3f40
// Status: ok

void FUN_1419b3f40(longlong param_1,longlong *param_2)

{
  longlong *plVar1;
  undefined8 uVar2;
  longlong *plVar3;
  longlong alStack_18 [2];
  
  plVar1 = (longlong *)(param_1 + 0x270);
  if ((int)param_2[1] < 2) {
    uVar2 = FUN_1414e04a0();
    plVar3 = (longlong *)FUN_1414dbbd0(uVar2,alStack_18);
    if (plVar1 != plVar3) {
      if (*plVar1 != 0) {
        FUN_141ca4720();
      }
      *plVar1 = *plVar3;
      *plVar3 = 0;
      *(int *)(param_1 + 0x278) = (int)plVar3[1];
      *(undefined4 *)(param_1 + 0x27c) = *(undefined4 *)((longlong)plVar3 + 0xc);
      plVar3[1] = 0;
    }
    if (alStack_18[0] != 0) {
      FUN_141ca4720();
    }
  }
  else {
    FUN_140804c60(plVar1);
  }
  if (*param_2 != 0) {
    FUN_141ca4720();
  }
  return;
}


