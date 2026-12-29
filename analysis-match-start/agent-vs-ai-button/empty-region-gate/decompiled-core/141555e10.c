// Entry: 141555e10
// Requested addresses: 141555e10
// Status: ok

void FUN_141555e10(longlong param_1,longlong *param_2,byte param_3,longlong *param_4)

{
  bool bVar1;
  char cVar2;
  undefined4 uVar3;
  undefined1 **ppuVar4;
  undefined8 uVar5;
  undefined8 *puVar6;
  longlong lVar7;
  int *piVar8;
  int iVar9;
  longlong lVar10;
  undefined1 **ppuStackX_8;
  longlong *plStackX_10;
  byte bStackX_18;
  longlong *plStackX_20;
  undefined1 *puStack_178;
  undefined8 uStack_170;
  undefined1 **ppuStack_168;
  undefined1 *puStack_160;
  int iStack_158;
  undefined1 *puStack_150;
  undefined4 uStack_148;
  undefined4 uStack_144;
  longlong alStack_140 [3];
  undefined *puStack_128;
  undefined4 uStack_120;
  undefined8 uStack_118;
  undefined *puStack_108;
  longlong lStack_100;
  longlong lStack_f8;
  longlong lStack_d0;
  undefined1 auStack_b8 [120];
  
  ppuStackX_8 = (undefined1 **)((ulonglong)ppuStackX_8 & 0xffffffff00000000);
  ppuStack_168 = &puStack_178;
  puStack_178 = (undefined1 *)0x0;
  iVar9 = (int)param_2[1];
  lVar7 = *param_2;
  uStack_170 = CONCAT44(uStack_170._4_4_,iVar9);
  plStackX_10 = param_2;
  bStackX_18 = param_3;
  plStackX_20 = param_4;
  if (iVar9 == 0) {
    uStack_170 = 0;
  }
  else {
    FUN_1408132f0(&puStack_178,iVar9,0);
    func_0x0001443f7454(puStack_178,lVar7,(longlong)iVar9 * 2);
  }
  ppuStack_168 = &puStack_178;
  cVar2 = FUN_14105ed10(param_1 + 0x298,&puStack_178);
  if (puStack_178 != (undefined1 *)0x0) {
    FUN_141ca4720();
  }
  if (cVar2 == '\0') {
    ppuVar4 = (undefined1 **)FUN_140805450(&puStack_160,param_2);
    ppuStack_168 = ppuVar4;
    FUN_14151aa20(param_1 + 0x298,ppuVar4);
    if (*ppuVar4 != (undefined1 *)0x0) {
      FUN_141ca4720();
    }
    iVar9 = (int)param_4[1];
    bVar1 = 1 < iVar9;
    if (bVar1) {
      ppuStack_168 = &puStack_160;
      puStack_160 = (undefined1 *)0x0;
      lVar7 = *param_4;
      iStack_158 = iVar9;
      FUN_1408132f0(&puStack_160,iVar9,0);
      func_0x0001443f7454(puStack_160,lVar7,(longlong)iVar9 * 2);
      ppuVar4 = &puStack_160;
    }
    else {
      uVar5 = FUN_1414e04a0(param_1);
      ppuVar4 = (undefined1 **)FUN_1414dbbd0(uVar5,alStack_140);
    }
    ppuStackX_8 = &puStack_150;
    puStack_150 = (undefined1 *)0x0;
    puStack_150 = *ppuVar4;
    *ppuVar4 = (undefined1 *)0x0;
    uStack_148 = *(undefined4 *)(ppuVar4 + 1);
    uStack_144 = *(undefined4 *)((longlong)ppuVar4 + 0xc);
    ppuVar4[1] = (undefined1 *)0x0;
    if (bVar1) {
      ppuStackX_8 = (undefined1 **)((ulonglong)ppuStackX_8 & 0xffffffff00000000);
      if (puStack_160 != (undefined1 *)0x0) {
        FUN_141ca4720();
      }
    }
    if ((!bVar1) && (alStack_140[0] != 0)) {
      FUN_141ca4720();
    }
    puVar6 = (undefined8 *)FUN_141d7df70(&ppuStack_168,&UNK_144b823d8,1);
    lVar7 = FUN_141a48be0(*puVar6);
    puStack_178 = (undefined1 *)0x0;
    uStack_170 = 0;
    FUN_140813ba0(&puStack_178,10);
    iVar9 = (int)uStack_170 + 10;
    uStack_170 = CONCAT44(uStack_170._4_4_,iVar9);
    if (uStack_170._4_4_ < iVar9) {
      FUN_1408136b0(&puStack_178);
    }
    FUN_1408b88b0(puStack_178,10,&UNK_144b77830,10,0x3f);
    FUN_141d9d930(*(undefined8 *)(lVar7 + 0x28),&puStack_178,param_2);
    if (puStack_178 != (undefined1 *)0x0) {
      FUN_141ca4720();
    }
    puStack_178 = (undefined1 *)0x0;
    uStack_170 = 0;
    FUN_140813ba0(&puStack_178,5);
    iVar9 = (int)uStack_170 + 5;
    uStack_170 = CONCAT44(uStack_170._4_4_,iVar9);
    if (uStack_170._4_4_ < iVar9) {
      FUN_1408136b0(&puStack_178);
    }
    FUN_1408b88b0(puStack_178,5,&UNK_144b77020,5,0x3f);
    FUN_141d9d5e0(*(undefined8 *)(lVar7 + 0x28),&puStack_178,(double)param_3);
    if (puStack_178 != (undefined1 *)0x0) {
      FUN_141ca4720();
    }
    puStack_178 = (undefined1 *)0x0;
    uStack_170 = 0;
    FUN_140813ba0(&puStack_178,7);
    iVar9 = (int)uStack_170 + 7;
    uStack_170 = CONCAT44(uStack_170._4_4_,iVar9);
    if (uStack_170._4_4_ < iVar9) {
      FUN_1408136b0(&puStack_178);
    }
    FUN_1408b88b0(puStack_178,7,&UNK_144aa90c8,7,0x3f);
    FUN_141d9d930(*(undefined8 *)(lVar7 + 0x28),&puStack_178,&puStack_150);
    if (puStack_178 != (undefined1 *)0x0) {
      FUN_141ca4720();
    }
    piVar8 = (int *)FUN_14152e1b0(param_1 + 0x128,&ppuStackX_8,param_2);
    if (*piVar8 != -1) {
      ppuStackX_8 = &puStack_178;
      puStack_178 = (undefined1 *)0x0;
      uStack_170 = 0;
      uVar5 = FUN_1414e04a0(param_1);
      uVar3 = FUN_1414e24a0(uVar5,&puStack_178);
      FUN_14152e1b0(param_1 + 0x128,&ppuStackX_8,param_2);
      if ((int)ppuStackX_8 == -1) {
        lVar10 = 0;
      }
      else {
        lVar10 = (longlong)(int)ppuStackX_8 * 0x40 + *(longlong *)(param_1 + 0x128);
      }
      iVar9 = func_0x00014152e350(lVar10 + 0x10,bStackX_18,uVar3);
      if (iVar9 == -1) {
        FUN_14151f430(&puStack_128);
        puStack_128 = (undefined *)CONCAT44(puStack_128._4_4_,(uint)param_3);
        puStack_178 = auStack_b8;
        uStack_120 = uVar3;
        uVar5 = FUN_14151f310(auStack_b8,&puStack_128);
        FUN_14152e1b0(param_1 + 0x128,&ppuStackX_8,param_2);
        if ((int)ppuStackX_8 == -1) {
          lVar10 = 0;
        }
        else {
          lVar10 = (longlong)(int)ppuStackX_8 * 0x40 + *(longlong *)(param_1 + 0x128);
        }
        FUN_141525610(lVar10 + 0x10,uVar5);
        if (lStack_d0 != 0) {
          FUN_141ca4720();
        }
        if (lStack_f8 != 0) {
          FUN_141ca4720();
        }
      }
    }
    uVar5 = FUN_141a5bcd0(param_1);
    uStack_118 = 0;
    puStack_108 = &UNK_144501cc0;
    puStack_128 = &UNK_141526cf0;
    lStack_100 = param_1;
    FUN_141a716b0(uVar5,lVar7,&puStack_128);
    if (puStack_150 != (undefined1 *)0x0) {
      FUN_141ca4720();
    }
    if (*param_2 != 0) {
      FUN_141ca4720();
    }
  }
  else if (*param_2 != 0) {
    FUN_141ca4720();
  }
  if (*param_4 != 0) {
    FUN_141ca4720();
  }
  return;
}


