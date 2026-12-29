// Requested: 140ae56b0
// Entry: 140ae56b0
// End: 140ae5742
// Status: ok

ulonglong FUN_140ae56b0(longlong *param_1,longlong *param_2)

{
  uint uVar1;
  longlong *plVar2;
  longlong *plVar3;
  ulonglong uVar4;
  
  plVar2 = (longlong *)*param_1;
  uVar1 = *(uint *)(param_1 + 1);
  if (plVar2 != plVar2 + (int)uVar1) {
    plVar3 = plVar2;
    do {
      if (*plVar3 == *param_2) {
        uVar4 = (longlong)plVar3 - (longlong)plVar2 >> 3;
        if ((int)uVar4 != -1) {
          return uVar4;
        }
        break;
      }
      plVar3 = plVar3 + 1;
    } while (plVar3 != plVar2 + (int)uVar1);
  }
  *(uint *)(param_1 + 1) = uVar1 + 1;
  if (*(int *)((longlong)param_1 + 0xc) < (int)(uVar1 + 1)) {
    FUN_1408133f0(param_1,uVar1);
  }
  *(longlong *)((longlong)(int)uVar1 * 8 + *param_1) = *param_2;
  return (ulonglong)uVar1;
}

