// Function: FUN_141688940
// Entry: 141688940
// Status: ok

/* WARNING: Globals starting with '_' overlap smaller symbols at the same address */

void FUN_141688940(longlong param_1)

{
  undefined8 uVar1;
  undefined4 *puVar2;
  undefined4 *puVar3;
  int iVar4;
  longlong lVar5;
  longlong lVar6;
  undefined1 auStack_d8 [32];
  undefined1 auStack_b8 [8];
  undefined8 uStack_b0;
  int iStack_a8;
  undefined4 uStack_a4;
  longlong lStack_a0;
  int iStack_98;
  int iStack_94;
  undefined8 uStack_90;
  int iStack_88;
  undefined4 uStack_84;
  undefined8 *puStack_80;
  int iStack_78;
  undefined4 uStack_74;
  longlong lStack_70;
  int iStack_68;
  undefined4 uStack_64;
  longlong lStack_60;
  undefined4 *puStack_58;
  int iStack_50;
  undefined4 *puStack_48;
  int iStack_40;
  undefined8 uStack_38;
  ulonglong uStack_30;
  
  uStack_30 = _DAT_146061e68 ^ (ulonglong)auStack_d8;
  uStack_38 = (undefined8 **)CONCAT35(uStack_38._5_3_,0x504030201);
  puStack_48 = (undefined4 *)0x0;
  iStack_40 = 5;
  FUN_1408a2ef0(&puStack_48,5,0);
  puVar3 = puStack_48;
  *puStack_48 = (undefined4)uStack_38;
  *(undefined1 *)(puStack_48 + 1) = uStack_38._4_1_;
  uStack_38 = (undefined8 **)CONCAT35(uStack_38._5_3_,0x504030201);
  puStack_58 = (undefined4 *)0x0;
  iStack_50 = 5;
  FUN_1408a2ef0(&puStack_58,5,0);
  puVar2 = puStack_58;
  *puStack_58 = (undefined4)uStack_38;
  *(undefined1 *)(puStack_58 + 1) = uStack_38._4_1_;
  uStack_38 = (undefined8 **)&lStack_70;
  lStack_70 = 0;
  lVar5 = (longlong)iStack_50;
  iStack_68 = iStack_50;
  if (iStack_50 == 0) {
    uStack_64 = 0;
  }
  else {
    FUN_1408a2ef0(&lStack_70,iStack_50,0);
    func_0x0001443f7454(lStack_70,puVar2,lVar5);
  }
  iVar4 = iStack_40;
  lStack_a0 = 0;
  iStack_94 = 0;
  lVar5 = (longlong)iStack_40;
  iStack_98 = iStack_40;
  lStack_60 = param_1;
  if (iStack_40 == 0) {
    iStack_94 = 0;
  }
  else {
    FUN_1408a2ef0(&lStack_a0,iStack_40,0);
    func_0x0001443f7454(lStack_a0,puVar3,lVar5);
  }
  uStack_38 = &puStack_80;
  puStack_80 = (undefined8 *)0x0;
  iStack_78 = *(int *)(param_1 + 0x308);
  lVar6 = (longlong)iStack_78;
  uVar1 = *(undefined8 *)(param_1 + 0x300);
  if (iStack_78 == 0) {
    uStack_74 = 0;
  }
  else {
    FUN_140863300(&puStack_80,iStack_78,0);
    func_0x0001443f7454(puStack_80,uVar1,lVar6 << 3);
  }
  FUN_14165ffc0(auStack_b8,&puStack_80,&lStack_a0);
  uStack_38 = (undefined8 **)&uStack_90;
  puStack_80 = &uStack_b0;
  uStack_90 = 0;
  lVar6 = (longlong)iStack_98;
  iStack_88 = iStack_98;
  if (iStack_98 == 0) {
    uStack_84 = 0;
  }
  else {
    FUN_1408a2ef0(&uStack_90,iStack_98,0);
    func_0x0001443f7454(uStack_90,lStack_a0,lVar6);
  }
  uStack_b0 = 0;
  iStack_a8 = *(int *)(param_1 + 0x308);
  lVar6 = (longlong)iStack_a8;
  uVar1 = *(undefined8 *)(param_1 + 0x300);
  if (iStack_a8 == 0) {
    uStack_a4 = 0;
  }
  else {
    FUN_140863300(&uStack_b0,iStack_a8,0);
    func_0x0001443f7454(uStack_b0,uVar1,lVar6 << 3);
  }
  FUN_14165fc10(&lStack_70,&uStack_b0,&uStack_90);
  iStack_98 = iVar4;
  if ((iVar4 == 0) && (iStack_94 == 0)) {
    iStack_94 = 0;
  }
  else {
    FUN_1408a2ef0(&lStack_a0,iVar4);
    func_0x0001443f7454(lStack_a0,puVar3,lVar5);
  }
  puStack_80 = &uStack_b0;
  uStack_b0 = 0;
  iStack_a8 = *(int *)(param_1 + 0x318);
  lVar5 = (longlong)iStack_a8;
  uVar1 = *(undefined8 *)(param_1 + 0x310);
  if (iStack_a8 == 0) {
    uStack_a4 = 0;
  }
  else {
    FUN_140863300(&uStack_b0,iStack_a8,0);
    func_0x0001443f7454(uStack_b0,uVar1,lVar5 << 3);
  }
  FUN_14165ffc0(auStack_b8,&uStack_b0,&lStack_a0);
  lVar5 = lStack_a0;
  puStack_80 = &uStack_b0;
  uStack_38 = (undefined8 **)&uStack_90;
  uStack_b0 = 0;
  lVar6 = (longlong)iStack_98;
  iStack_a8 = iStack_98;
  if (iStack_98 == 0) {
    uStack_a4 = 0;
  }
  else {
    FUN_1408a2ef0(&uStack_b0,iStack_98,0);
    func_0x0001443f7454(uStack_b0,lVar5,lVar6);
  }
  uStack_90 = 0;
  iStack_88 = *(int *)(param_1 + 0x318);
  lVar6 = (longlong)iStack_88;
  uVar1 = *(undefined8 *)(param_1 + 0x310);
  if (iStack_88 == 0) {
    uStack_84 = 0;
  }
  else {
    FUN_140863300(&uStack_90,iStack_88,0);
    func_0x0001443f7454(uStack_90,uVar1,lVar6 << 3);
  }
  FUN_14165fc10(&lStack_70,&uStack_90,&uStack_b0);
  if (lVar5 != 0) {
    FUN_141ca4720(lVar5);
  }
  if (lStack_70 != 0) {
    FUN_141ca4720();
  }
  FUN_141ca4720(puVar2);
  FUN_141ca4720(puVar3);
  FUN_1443f1b00(uStack_30 ^ (ulonglong)auStack_d8);
  return;
}


