// Entry: 141b83c60
// Requested addresses: 141b83c60
// Status: ok

void FUN_141b83c60(undefined8 param_1,longlong param_2)

{
  int aiStackX_10 [2];
  
  aiStackX_10[0] = 0;
  FUN_141f59020();
  if (*(longlong *)(param_2 + 0x20) == 0) {
    *(undefined8 *)(param_2 + 0x80) = *(undefined8 *)(*(longlong *)(param_2 + 0x80) + 0x20);
    func_0x000141f7f180(param_2,aiStackX_10);
  }
  else {
    func_0x000141f7f150(param_2,*(undefined8 *)(param_2 + 0x18),aiStackX_10);
  }
  *(ulonglong *)(param_2 + 0x20) =
       (ulonglong)(*(longlong *)(param_2 + 0x20) != 0) + *(longlong *)(param_2 + 0x20);
  func_0x000141a2fae0(param_1,aiStackX_10[0] != 0);
  return;
}


