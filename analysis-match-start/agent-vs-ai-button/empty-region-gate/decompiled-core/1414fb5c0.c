// Entry: 1414fb5c0
// Requested addresses: 1414fb5c0
// Status: ok

void FUN_1414fb5c0(longlong param_1,undefined1 param_2,int param_3,longlong *param_4,
                  undefined4 param_5)

{
  undefined1 uVar1;
  longlong lVar2;
  undefined8 *puVar3;
  longlong *plVar4;
  undefined8 uVar5;
  undefined *puVar6;
  int iVar7;
  undefined *puVar8;
  undefined8 uStack_c8;
  undefined8 uStack_c0;
  undefined *puStack_b8;
  undefined8 uStack_b0;
  longlong lStack_a8;
  undefined8 uStack_a0;
  undefined *puStack_98;
  int iStack_90;
  undefined4 uStack_8c;
  longlong alStack_88 [3];
  longlong *plStack_70;
  longlong alStack_68 [5];
  
  uStack_c8 = (undefined **)((ulonglong)uStack_c8 & 0xffffffff00000000);
  plStack_70 = param_4;
  alStack_88[2] = FUN_141a5bcd0();
  uStack_c8 = &puStack_b8;
  puStack_b8 = (undefined *)0x0;
  iVar7 = (int)param_4[1];
  lVar2 = *param_4;
  uStack_b0 = CONCAT44(uStack_b0._4_4_,iVar7);
  if (iVar7 == 0) {
    uStack_b0 = 0;
  }
  else {
    FUN_1408132f0(&puStack_b8,iVar7,0);
    func_0x0001443f7454(puStack_b8,lVar2,(longlong)iVar7 * 2);
  }
  lVar2 = FUN_1414e0510(*(undefined8 *)(param_1 + 0xb0),&puStack_b8,param_5);
  if (lVar2 != 0) {
    uStack_c8 = &puStack_98;
    puStack_98 = (undefined *)0x0;
    iStack_90 = *(int *)(param_1 + 0x100);
    lVar2 = (longlong)iStack_90;
    uVar5 = *(undefined8 *)(param_1 + 0xf8);
    if (iStack_90 == 0) {
      uStack_8c = 0;
    }
    else {
      FUN_1408132f0(&puStack_98,iStack_90,0);
      func_0x0001443f7454(puStack_98,uVar5,lVar2 * 2);
    }
    if (iStack_90 < 2) {
      if (puStack_98 != (undefined *)0x0) {
        FUN_141ca4720();
      }
    }
    else {
      puVar3 = (undefined8 *)FUN_141d52820(&uStack_c8);
      *(undefined8 *)(*(longlong *)(param_1 + 0x140) + 0x58) = *puVar3;
      plVar4 = (longlong *)FUN_140805450(alStack_88,param_4);
      lStack_a8 = *plVar4;
      *plVar4 = 0;
      uStack_a0 = plVar4[1];
      plVar4[1] = 0;
      uStack_c8._4_4_ = (undefined4)((ulonglong)&lStack_a8 >> 0x20);
      uStack_c8 = (undefined **)CONCAT44(uStack_c8._4_4_,0x201);
      if (*plVar4 != 0) {
        FUN_141ca4720();
      }
      lVar2 = *(longlong *)(param_1 + 0x140);
      plVar4 = (longlong *)(lVar2 + 0x60);
      if (plVar4 != &lStack_a8) {
        if (*plVar4 != 0) {
          FUN_141ca4720();
        }
        *plVar4 = lStack_a8;
        lStack_a8 = 0;
        *(undefined4 *)(lVar2 + 0x68) = (undefined4)uStack_a0;
        *(undefined4 *)(lVar2 + 0x6c) = uStack_a0._4_4_;
        uStack_a0 = 0;
      }
      if (lStack_a8 != 0) {
        FUN_141ca4720();
      }
      *(undefined1 *)(*(longlong *)(param_1 + 0x140) + 0x70) = param_2;
      *(int *)(*(longlong *)(param_1 + 0x140) + 0x74) = param_3;
      FUN_140804c60(*(longlong *)(param_1 + 0x140) + 0x78,&puStack_98);
      puVar3 = (undefined8 *)FUN_141d7df70(&lStack_a8,&UNK_144b7e308,1);
      lVar2 = FUN_141a48be0(*puVar3);
      uStack_c8 = (undefined **)0x0;
      uStack_c0 = 0;
      FUN_140813ba0(&uStack_c8,8);
      iVar7 = (int)uStack_c0 + 8;
      uStack_c0 = CONCAT44(uStack_c0._4_4_,iVar7);
      if (uStack_c0._4_4_ < iVar7) {
        FUN_1408136b0(&uStack_c8);
      }
      FUN_1408b88b0(uStack_c8,8,&UNK_144b7df78,8,0x3f);
      FUN_141d9d4c0(*(undefined8 *)(lVar2 + 0x28),&uStack_c8,param_2);
      if (uStack_c8 != (undefined **)0x0) {
        FUN_141ca4720();
      }
      uStack_c8 = (undefined **)0x0;
      uStack_c0 = 0;
      FUN_140813ba0(&uStack_c8,0xc);
      iVar7 = (int)uStack_c0 + 0xc;
      uStack_c0 = CONCAT44(uStack_c0._4_4_,iVar7);
      if (uStack_c0._4_4_ < iVar7) {
        FUN_1408136b0(&uStack_c8);
      }
      FUN_1408b88b0(uStack_c8,0xc,&UNK_144b7bd28,0xc,0x3f);
      FUN_141d9d5e0(*(undefined8 *)(lVar2 + 0x28),&uStack_c8,(double)param_3);
      if (uStack_c8 != (undefined **)0x0) {
        FUN_141ca4720();
      }
      uStack_c8 = (undefined **)0x0;
      uStack_c0 = 0;
      FUN_140813ba0(&uStack_c8,4);
      iVar7 = (int)uStack_c0 + 4;
      uStack_c0 = CONCAT44(uStack_c0._4_4_,iVar7);
      if (uStack_c0._4_4_ < iVar7) {
        FUN_1408136b0(&uStack_c8);
      }
      FUN_1408b88b0(uStack_c8,4,&UNK_14460a048,4,0x3f);
      FUN_141d9d930(*(undefined8 *)(lVar2 + 0x28),&uStack_c8,param_4);
      if (uStack_c8 != (undefined **)0x0) {
        FUN_141ca4720();
      }
      uStack_c8 = (undefined **)0x0;
      uStack_c0 = 0;
      FUN_140813ba0(&uStack_c8,7);
      iVar7 = (int)uStack_c0 + 7;
      uStack_c0 = CONCAT44(uStack_c0._4_4_,iVar7);
      if (uStack_c0._4_4_ < iVar7) {
        FUN_1408136b0(&uStack_c8);
      }
      FUN_1408b88b0(uStack_c8,7,&UNK_144aa90c8,7,0x3f);
      FUN_141d9d930(*(undefined8 *)(lVar2 + 0x28),&uStack_c8,&puStack_98);
      if (uStack_c8 != (undefined **)0x0) {
        FUN_141ca4720();
      }
      uVar1 = *(undefined1 *)(param_1 + 0x2e2);
      uStack_c8 = (undefined **)0x0;
      uStack_c0 = 0;
      FUN_140813ba0(&uStack_c8,7);
      iVar7 = (int)uStack_c0 + 7;
      uStack_c0 = CONCAT44(uStack_c0._4_4_,iVar7);
      if (uStack_c0._4_4_ < iVar7) {
        FUN_1408136b0(&uStack_c8);
      }
      FUN_1408b88b0(uStack_c8,7,&UNK_144b7e06c,7,0x3f);
      FUN_141d9d4c0(*(undefined8 *)(lVar2 + 0x28),&uStack_c8,uVar1);
      if (uStack_c8 != (undefined **)0x0) {
        FUN_141ca4720();
      }
      puStack_b8 = (undefined *)0x0;
      uStack_b0 = 0;
      FUN_140813ba0(&puStack_b8,0xd);
      iVar7 = (int)uStack_b0 + 0xd;
      uStack_b0 = CONCAT44(uStack_b0._4_4_,iVar7);
      if (uStack_b0._4_4_ < iVar7) {
        FUN_1408136b0(&puStack_b8);
      }
      FUN_1408b88b0(puStack_b8,0xd,&UNK_144b7df90,0xd,0x3f);
      alStack_88[0] = 0;
      alStack_88[1] = 0;
      uStack_c8 = (undefined **)CONCAT44(uStack_c8._4_4_,0x401);
      FUN_141c42ea0(alStack_88,param_5);
      FUN_141d9d930(*(undefined8 *)(lVar2 + 0x28),&puStack_b8,alStack_88);
      if (alStack_88[0] != 0) {
        FUN_141ca4720();
      }
      if (puStack_b8 != (undefined *)0x0) {
        FUN_141ca4720();
      }
      puStack_b8 = (undefined *)0x0;
      uStack_b0 = 0;
      FUN_140813ba0(&puStack_b8,0xe);
      iVar7 = (int)uStack_b0 + 0xe;
      uStack_b0 = CONCAT44(uStack_b0._4_4_,iVar7);
      if (uStack_b0._4_4_ < iVar7) {
        FUN_1408136b0(&puStack_b8);
      }
      FUN_1408b88b0(puStack_b8,0xe,&UNK_144b7e318,0xe,0x3f);
      uVar5 = func_0x000141736e80(param_1);
      uVar5 = FUN_14172f780(uVar5,alStack_88);
      FUN_141d9d930(*(undefined8 *)(lVar2 + 0x28),&puStack_b8,uVar5);
      if (alStack_88[0] != 0) {
        FUN_141ca4720();
      }
      if (puStack_b8 != (undefined *)0x0) {
        FUN_141ca4720();
      }
      puStack_b8 = (undefined *)0x0;
      uStack_b0 = 0;
      FUN_140813ba0(&puStack_b8,0x14);
      iVar7 = (int)uStack_b0 + 0x14;
      uStack_b0 = CONCAT44(uStack_b0._4_4_,iVar7);
      if (uStack_b0._4_4_ < iVar7) {
        FUN_1408136b0(&puStack_b8);
      }
      FUN_1408b88b0(puStack_b8,0x14,&UNK_144b7e328,0x14,0x3f);
      uVar5 = func_0x000141736e80(param_1);
      uVar5 = FUN_14172fb50(uVar5,alStack_88);
      FUN_141d9d930(*(undefined8 *)(lVar2 + 0x28),&puStack_b8,uVar5);
      if (alStack_88[0] != 0) {
        FUN_141ca4720();
      }
      if (puStack_b8 != (undefined *)0x0) {
        FUN_141ca4720();
      }
      puVar8 = &DAT_1444f7a80;
      puVar6 = &DAT_1444f7a80;
      if (iStack_90 != 0) {
        puVar6 = puStack_98;
      }
      if ((int)param_4[1] != 0) {
        puVar8 = (undefined *)*param_4;
      }
      FUN_141c51560(alStack_68,&UNK_144b7e340,param_5,puVar8,puVar6);
      FUN_141a71cf0(alStack_88[2],lVar2);
      FUN_1414fb4e0(param_1,*(undefined1 *)(param_1 + 0x2e2));
      if (alStack_68[0] != 0) {
        FUN_141ca4720();
      }
      if (puStack_98 != (undefined *)0x0) {
        FUN_141ca4720();
      }
    }
  }
  if (*param_4 != 0) {
    FUN_141ca4720();
  }
  return;
}


