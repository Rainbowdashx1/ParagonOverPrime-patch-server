// Requested: 141aeafd0
// Entry: 141aeafd0
// End: 141aeb0ef
// Status: ok

void FUN_141aeafd0(longlong *param_1,longlong param_2)

{
  longlong *plVar1;
  int iVar2;
  longlong *plStack_28;
  undefined8 uStack_20;
  longlong lStack_18;
  undefined8 uStack_10;
  
  lStack_18 = 0;
  uStack_10 = 0;
  FUN_141f58f70();
  if (*(longlong *)(param_2 + 0x20) == 0) {
    *(undefined8 *)(param_2 + 0x80) = *(undefined8 *)(*(longlong *)(param_2 + 0x80) + 0x20);
    func_0x000141f7f180(param_2,&lStack_18);
  }
  else {
    func_0x000141f7f150(param_2,*(undefined8 *)(param_2 + 0x18),&lStack_18);
  }
  plStack_28 = (longlong *)0x0;
  uStack_20 = 0;
  FUN_141f58f70();
  if (*(longlong *)(param_2 + 0x20) == 0) {
    *(undefined8 *)(param_2 + 0x80) = *(undefined8 *)(*(longlong *)(param_2 + 0x80) + 0x20);
    func_0x000141f7f180(param_2,&plStack_28);
  }
  else {
    func_0x000141f7f150(param_2,*(undefined8 *)(param_2 + 0x18),&plStack_28);
  }
  *(ulonglong *)(param_2 + 0x20) =
       (ulonglong)(*(longlong *)(param_2 + 0x20) != 0) + *(longlong *)(param_2 + 0x20);
  (**(code **)(*param_1 + 0xdf8))(param_1,&lStack_18,&plStack_28);
  plVar1 = plStack_28;
  for (iVar2 = (int)uStack_20; iVar2 != 0; iVar2 = iVar2 + -1) {
    if (*plVar1 != 0) {
      FUN_141ca4720();
    }
    plVar1 = plVar1 + 2;
  }
  if (plStack_28 != (longlong *)0x0) {
    FUN_141ca4720(plStack_28);
  }
  if (lStack_18 != 0) {
    FUN_141ca4720();
  }
  return;
}

