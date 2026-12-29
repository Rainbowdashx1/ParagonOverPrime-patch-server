// Entry: 141b83690
// Requested addresses: 141b83690
// Status: ok

void FUN_141b83690(undefined8 param_1,longlong param_2)

{
  undefined1 auStackX_10 [24];
  
  auStackX_10[0] = 0;
  FUN_141f14af0();
  if (*(longlong *)(param_2 + 0x20) == 0) {
    *(undefined8 *)(param_2 + 0x80) = *(undefined8 *)(*(longlong *)(param_2 + 0x80) + 0x20);
    func_0x000141f7f180(param_2,auStackX_10);
  }
  else {
    func_0x000141f7f150(param_2,*(undefined8 *)(param_2 + 0x18),auStackX_10);
  }
  *(ulonglong *)(param_2 + 0x20) =
       (ulonglong)(*(longlong *)(param_2 + 0x20) != 0) + *(longlong *)(param_2 + 0x20);
  FUN_141a25e20(param_1,auStackX_10[0]);
  return;
}


