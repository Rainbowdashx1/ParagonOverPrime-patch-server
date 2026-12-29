// Entry: 141bb1150
// Status: ok

/* WARNING: Globals starting with '_' overlap smaller symbols at the same address */

void FUN_141bb1150(undefined8 param_1,longlong param_2,undefined8 *param_3)

{
  undefined8 uVar1;
  bool bVar2;
  undefined1 auStack_e8 [32];
  undefined1 uStack_c8;
  undefined1 uStack_c0;
  undefined1 uStack_b8;
  undefined1 uStack_a8;
  undefined1 auStack_a7 [3];
  int iStack_a4;
  undefined4 auStack_a0 [2];
  undefined8 uStack_98;
  undefined8 uStack_90;
  undefined8 uStack_88;
  undefined8 uStack_80;
  undefined4 uStack_78;
  undefined4 uStack_74;
  undefined4 uStack_70;
  undefined4 uStack_6c;
  uint uStack_68;
  uint uStack_64;
  uint uStack_60;
  uint uStack_5c;
  undefined4 uStack_58;
  undefined4 uStack_54;
  undefined4 uStack_50;
  uint uStack_4c;
  undefined8 uStack_48;
  undefined8 uStack_40;
  uint uStack_38;
  uint uStack_34;
  uint uStack_30;
  uint uStack_2c;
  ulonglong uStack_28;
  
  uStack_28 = _DAT_146061e68 ^ (ulonglong)auStack_e8;
  uStack_90 = 0;
  FUN_141f59d30();
  if (*(longlong *)(param_2 + 0x20) == 0) {
    *(undefined8 *)(param_2 + 0x80) = *(undefined8 *)(*(longlong *)(param_2 + 0x80) + 0x20);
    func_0x000141f7f180(param_2,&uStack_90);
  }
  else {
    func_0x000141f7f150(param_2,*(undefined8 *)(param_2 + 0x18),&uStack_90);
  }
  auStack_a0[0] = 0;
  FUN_141f59650();
  if (*(longlong *)(param_2 + 0x20) == 0) {
    *(undefined8 *)(param_2 + 0x80) = *(undefined8 *)(*(longlong *)(param_2 + 0x80) + 0x20);
    func_0x000141f7f180(param_2,auStack_a0);
  }
  else {
    func_0x000141f7f150(param_2,*(undefined8 *)(param_2 + 0x18),auStack_a0);
  }
  uStack_98 = 0;
  FUN_141f59b20();
  if (*(longlong *)(param_2 + 0x20) == 0) {
    *(undefined8 *)(param_2 + 0x80) = *(undefined8 *)(*(longlong *)(param_2 + 0x80) + 0x20);
    func_0x000141f7f180(param_2,&uStack_98);
  }
  else {
    func_0x000141f7f150(param_2,*(undefined8 *)(param_2 + 0x18),&uStack_98);
  }
  uStack_48 = 0;
  uStack_40 = 0;
  uStack_38 = _DAT_1460b5b80 & _DAT_1460b5b90;
  uStack_34 = uRam00000001460b5b84 & uRam00000001460b5b94;
  uStack_30 = uRam00000001460b5b88 & uRam00000001460b5b98;
  uStack_2c = uRam00000001460b5b8c & uRam00000001460b5b9c;
  uStack_58 = 0;
  uStack_54 = 0;
  uStack_50 = 0;
  uStack_4c = uRam00000001460b5b8c;
  FUN_141f61610();
  if (*(longlong *)(param_2 + 0x20) == 0) {
    *(undefined8 *)(param_2 + 0x80) = *(undefined8 *)(*(longlong *)(param_2 + 0x80) + 0x20);
    func_0x000141f7f180(param_2,&uStack_58);
  }
  else {
    func_0x000141f7f150(param_2,*(undefined8 *)(param_2 + 0x18),&uStack_58);
  }
  iStack_a4 = 0;
  FUN_141f59020();
  if (*(longlong *)(param_2 + 0x20) == 0) {
    *(undefined8 *)(param_2 + 0x80) = *(undefined8 *)(*(longlong *)(param_2 + 0x80) + 0x20);
    func_0x000141f7f180(param_2,&iStack_a4);
  }
  else {
    func_0x000141f7f150(param_2,*(undefined8 *)(param_2 + 0x18),&iStack_a4);
  }
  bVar2 = iStack_a4 != 0;
  auStack_a7[0] = 0;
  FUN_141f590d0();
  if (*(longlong *)(param_2 + 0x20) == 0) {
    *(undefined8 *)(param_2 + 0x80) = *(undefined8 *)(*(longlong *)(param_2 + 0x80) + 0x20);
    func_0x000141f7f180(param_2,auStack_a7);
  }
  else {
    func_0x000141f7f150(param_2,*(undefined8 *)(param_2 + 0x18),auStack_a7);
  }
  uStack_a8 = 0;
  FUN_141f14af0();
  if (*(longlong *)(param_2 + 0x20) == 0) {
    *(undefined8 *)(param_2 + 0x80) = *(undefined8 *)(*(longlong *)(param_2 + 0x80) + 0x20);
    func_0x000141f7f180(param_2,&uStack_a8);
  }
  else {
    func_0x000141f7f150(param_2,*(undefined8 *)(param_2 + 0x18),&uStack_a8);
  }
  uStack_88 = CONCAT44(uStack_54,uStack_58);
  uStack_80 = CONCAT44(uStack_4c,uStack_50);
  uStack_b8 = uStack_a8;
  uStack_c0 = auStack_a7[0];
  *(ulonglong *)(param_2 + 0x20) =
       (ulonglong)(*(longlong *)(param_2 + 0x20) != 0) + *(longlong *)(param_2 + 0x20);
  uStack_78 = (undefined4)uStack_48;
  uStack_74 = uStack_48._4_4_;
  uStack_70 = (undefined4)uStack_40;
  uStack_6c = uStack_40._4_4_;
  uStack_68 = uStack_38;
  uStack_64 = uStack_34;
  uStack_60 = uStack_30;
  uStack_5c = uStack_2c;
  uStack_c8 = bVar2;
  uVar1 = FUN_141616a20(uStack_90,auStack_a0[0],uStack_98,&uStack_88);
  *param_3 = uVar1;
  FUN_1443f1b00(uStack_28 ^ (ulonglong)auStack_e8);
  return;
}


