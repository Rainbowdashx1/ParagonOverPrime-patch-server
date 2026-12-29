// Entry: 1414d5c90
// Requested addresses: 1414d5c90
// Status: ok

undefined8 FUN_1414d5c90(longlong param_1)

{
  longlong lVar1;
  undefined8 uVar2;
  int iVar3;
  int iVar4;
  int iVar5;
  longlong lStack_78;
  ulonglong uStack_70;
  longlong lStack_68;
  ulonglong uStack_60;
  longlong lStack_58;
  ulonglong uStack_50;
  longlong lStack_48;
  ulonglong uStack_40;
  longlong alStack_38 [2];
  
  iVar3 = 0;
  uVar2 = 0;
  iVar4 = *(int *)(param_1 + 0x1e0);
  FUN_1414e3d50(param_1,&lStack_48,1);
  lVar1 = lStack_48;
  lStack_78 = 0;
  iVar5 = (int)uStack_40;
  uStack_70 = CONCAT44(uStack_70._4_4_,iVar5);
  if (iVar5 == 0) {
    uStack_70 = uStack_40 & 0xffffffff;
  }
  else {
    FUN_1408132f0(&lStack_78,uStack_40 & 0xffffffff,0);
    func_0x0001443f7454(lStack_78,lVar1,(longlong)iVar5 * 2);
  }
  lVar1 = FUN_1414e0510(*(undefined8 *)(param_1 + 0xb0),&lStack_78,1);
  if ((((lVar1 == 0) || (*(char *)(lVar1 + 0x30) == '\0')) || (*(char *)(lVar1 + 0x31) == '\x01'))
     || (iVar4 < 2)) {
    lStack_78 = 0;
    uStack_70 = 0;
    FUN_141c42ea0(&lStack_78,5);
    uVar2 = FUN_1414dbac0(param_1,alStack_38,1);
    FUN_141c42e00(uVar2,&UNK_1445a0c2c,1);
    if ((int)uStack_70 == 0) {
      iVar4 = 0;
    }
    else {
      iVar4 = (int)uStack_70 + -1;
    }
    FUN_141c42e00(uVar2,lStack_78,iVar4);
    FUN_140804c60(param_1 + 0x1d8,uVar2);
    if (alStack_38[0] != 0) {
      FUN_141ca4720();
    }
    if (lStack_78 != 0) {
      FUN_141ca4720();
    }
    uVar2 = 1;
  }
  iVar4 = *(int *)(param_1 + 0x1f0);
  FUN_1414e3d50(param_1,&lStack_58,7);
  lVar1 = lStack_58;
  lStack_78 = 0;
  iVar5 = (int)uStack_50;
  uStack_70 = CONCAT44(uStack_70._4_4_,iVar5);
  if (iVar5 == 0) {
    uStack_70 = uStack_50 & 0xffffffff;
  }
  else {
    FUN_1408132f0(&lStack_78,uStack_50 & 0xffffffff,0);
    func_0x0001443f7454(lStack_78,lVar1,(longlong)iVar5 * 2);
  }
  lVar1 = FUN_1414e0510(*(undefined8 *)(param_1 + 0xb0),&lStack_78,7);
  if (((lVar1 == 0) || (*(char *)(lVar1 + 0x30) == '\0')) ||
     ((*(char *)(lVar1 + 0x31) == '\x01' || (iVar4 < 2)))) {
    lStack_78 = 0;
    uStack_70 = 0;
    FUN_141c42ea0(&lStack_78,5);
    uVar2 = FUN_1414dbac0(param_1,alStack_38,7);
    FUN_141c42e00(uVar2,&UNK_1445a0c2c,1);
    if ((int)uStack_70 == 0) {
      iVar4 = 0;
    }
    else {
      iVar4 = (int)uStack_70 + -1;
    }
    FUN_141c42e00(uVar2,lStack_78,iVar4);
    FUN_140804c60(param_1 + 0x1e8,uVar2);
    if (alStack_38[0] != 0) {
      FUN_141ca4720();
    }
    if (lStack_78 != 0) {
      FUN_141ca4720();
    }
    uVar2 = 1;
  }
  FUN_1414e3d50(param_1,&lStack_68,10);
  lVar1 = lStack_68;
  lStack_78 = 0;
  iVar4 = (int)uStack_60;
  uStack_70 = CONCAT44(uStack_70._4_4_,iVar4);
  if (iVar4 == 0) {
    uStack_70 = uStack_60 & 0xffffffff;
  }
  else {
    FUN_1408132f0(&lStack_78,uStack_60 & 0xffffffff,0);
    func_0x0001443f7454(lStack_78,lVar1,(longlong)iVar4 * 2);
  }
  lVar1 = FUN_1414e0510(*(undefined8 *)(param_1 + 0xb0),&lStack_78,10);
  if (((lVar1 == 0) || (*(char *)(lVar1 + 0x30) == '\0')) || (*(char *)(lVar1 + 0x31) == '\x01')) {
    lStack_78 = 0;
    uStack_70 = 0;
    FUN_141c42ea0(&lStack_78,5);
    uVar2 = FUN_1414dbac0(param_1,alStack_38,10);
    FUN_141c42e00(uVar2,&UNK_1445a0c2c,1);
    if ((int)uStack_70 != 0) {
      iVar3 = (int)uStack_70 + -1;
    }
    FUN_141c42e00(uVar2,lStack_78,iVar3);
    FUN_140804c60(param_1 + 0x1e8,uVar2);
    if (alStack_38[0] != 0) {
      FUN_141ca4720();
    }
    if (lStack_78 != 0) {
      FUN_141ca4720();
    }
    uVar2 = 1;
  }
  if (lStack_68 != 0) {
    FUN_141ca4720();
  }
  if (lStack_58 != 0) {
    FUN_141ca4720();
  }
  if (lStack_48 != 0) {
    FUN_141ca4720();
  }
  return uVar2;
}


