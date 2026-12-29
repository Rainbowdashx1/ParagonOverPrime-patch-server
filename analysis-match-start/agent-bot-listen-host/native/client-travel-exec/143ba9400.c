// Entry: 143ba9400
// Status: ok

void FUN_143ba9400(longlong *param_1,longlong param_2)

{
  bool bVar1;
  undefined1 auStackX_8 [8];
  int aiStackX_10 [2];
  undefined8 uStack_48;
  undefined8 uStack_40;
  longlong alStack_38 [2];
  undefined4 uStack_28;
  undefined4 uStack_24;
  undefined4 uStack_20;
  undefined4 uStack_1c;
  
  alStack_38[0] = 0;
  alStack_38[1] = 0;
  FUN_141f5a0a0();
  if (*(longlong *)(param_2 + 0x20) == 0) {
    *(undefined8 *)(param_2 + 0x80) = *(undefined8 *)(*(longlong *)(param_2 + 0x80) + 0x20);
    func_0x000141f7f180(param_2,alStack_38);
  }
  else {
    func_0x000141f7f150(param_2,*(undefined8 *)(param_2 + 0x18),alStack_38);
  }
  auStackX_8[0] = 0;
  FUN_141f590d0();
  if (*(longlong *)(param_2 + 0x20) == 0) {
    *(undefined8 *)(param_2 + 0x80) = *(undefined8 *)(*(longlong *)(param_2 + 0x80) + 0x20);
    func_0x000141f7f180(param_2,auStackX_8);
  }
  else {
    func_0x000141f7f150(param_2,*(undefined8 *)(param_2 + 0x18),auStackX_8);
  }
  aiStackX_10[0] = 0;
  FUN_141f59020();
  if (*(longlong *)(param_2 + 0x20) == 0) {
    *(undefined8 *)(param_2 + 0x80) = *(undefined8 *)(*(longlong *)(param_2 + 0x80) + 0x20);
    func_0x000141f7f180(param_2,aiStackX_10);
  }
  else {
    func_0x000141f7f150(param_2,*(undefined8 *)(param_2 + 0x18),aiStackX_10);
  }
  bVar1 = aiStackX_10[0] != 0;
  uStack_48 = 0;
  uStack_40 = 0;
  FUN_141f61610();
  if (*(longlong *)(param_2 + 0x20) == 0) {
    *(undefined8 *)(param_2 + 0x80) = *(undefined8 *)(*(longlong *)(param_2 + 0x80) + 0x20);
    func_0x000141f7f180(param_2,&uStack_48);
  }
  else {
    func_0x000141f7f150(param_2,*(undefined8 *)(param_2 + 0x18),&uStack_48);
  }
  uStack_28 = (undefined4)uStack_48;
  uStack_24 = uStack_48._4_4_;
  uStack_20 = (undefined4)uStack_40;
  uStack_1c = uStack_40._4_4_;
  *(ulonglong *)(param_2 + 0x20) =
       (ulonglong)(*(longlong *)(param_2 + 0x20) != 0) + *(longlong *)(param_2 + 0x20);
  (**(code **)(*param_1 + 0x8c8))(param_1,alStack_38,auStackX_8[0],bVar1,&uStack_28);
  if (alStack_38[0] != 0) {
    FUN_141ca4720();
  }
  return;
}


