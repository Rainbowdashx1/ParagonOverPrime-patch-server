// Entry: 141b95ad0
// Requested addresses: 141b95ad0
// Status: ok

void FUN_141b95ad0(undefined8 param_1,longlong param_2,longlong *param_3)

{
  longlong *plVar1;
  longlong alStack_18 [2];
  
  *(ulonglong *)(param_2 + 0x20) =
       (ulonglong)(*(longlong *)(param_2 + 0x20) != 0) + *(longlong *)(param_2 + 0x20);
  plVar1 = (longlong *)FUN_1414dbbd0(param_1,alStack_18);
  if (param_3 != plVar1) {
    if (*param_3 != 0) {
      FUN_141ca4720();
    }
    *param_3 = *plVar1;
    *plVar1 = 0;
    *(int *)(param_3 + 1) = (int)plVar1[1];
    *(undefined4 *)((longlong)param_3 + 0xc) = *(undefined4 *)((longlong)plVar1 + 0xc);
    plVar1[1] = 0;
  }
  if (alStack_18[0] != 0) {
    FUN_141ca4720();
  }
  return;
}


