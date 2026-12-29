// Requested: 141ae6520
// Entry: 141ae6520
// End: 141ae65aa
// Status: ok

void FUN_141ae6520(longlong *param_1,longlong param_2)

{
  int aiStackX_8 [2];
  
  aiStackX_8[0] = 0;
  FUN_141f59020();
  if (*(longlong *)(param_2 + 0x20) == 0) {
    *(undefined8 *)(param_2 + 0x80) = *(undefined8 *)(*(longlong *)(param_2 + 0x80) + 0x20);
    func_0x000141f7f180(param_2,aiStackX_8);
  }
  else {
    func_0x000141f7f150(param_2,*(undefined8 *)(param_2 + 0x18),aiStackX_8);
  }
  *(ulonglong *)(param_2 + 0x20) =
       (ulonglong)(*(longlong *)(param_2 + 0x20) != 0) + *(longlong *)(param_2 + 0x20);
  (**(code **)(*param_1 + 0xf60))(param_1,aiStackX_8[0] != 0);
  return;
}

