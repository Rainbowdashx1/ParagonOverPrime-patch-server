// Entry: 141ab0c70
// Requested addresses: 141ab0c70
// Status: ok

void FUN_141ab0c70(undefined8 param_1,longlong param_2,undefined8 param_3)

{
  undefined8 uVar1;
  longlong *plVar2;
  longlong *plStack_18;
  int iStack_10;
  
  *(ulonglong *)(param_2 + 0x20) =
       (ulonglong)(*(longlong *)(param_2 + 0x20) != 0) + *(longlong *)(param_2 + 0x20);
  uVar1 = FUN_141a0b790(param_1,&plStack_18);
  FUN_141178160(param_3,uVar1);
  plVar2 = plStack_18;
  if (iStack_10 != 0) {
    do {
      if (*plVar2 != 0) {
        FUN_141ca4720();
      }
      plVar2 = plVar2 + 2;
      iStack_10 = iStack_10 + -1;
    } while (iStack_10 != 0);
  }
  if (plStack_18 != (longlong *)0x0) {
    FUN_141ca4720(plStack_18);
  }
  return;
}


