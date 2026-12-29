// Entry: 141b837a0
// Requested addresses: 141b837a0
// Status: ok

void FUN_141b837a0(undefined8 param_1,longlong param_2)

{
  undefined8 uStackX_10;
  
  uStackX_10 = 0;
  FUN_141f59d30();
  if (*(longlong *)(param_2 + 0x20) == 0) {
    *(undefined8 *)(param_2 + 0x80) = *(undefined8 *)(*(longlong *)(param_2 + 0x80) + 0x20);
    func_0x000141f7f180(param_2,&uStackX_10);
  }
  else {
    func_0x000141f7f150(param_2,*(undefined8 *)(param_2 + 0x18),&uStackX_10);
  }
  *(ulonglong *)(param_2 + 0x20) =
       (ulonglong)(*(longlong *)(param_2 + 0x20) != 0) + *(longlong *)(param_2 + 0x20);
  func_0x000141a26890(param_1,uStackX_10);
  return;
}


