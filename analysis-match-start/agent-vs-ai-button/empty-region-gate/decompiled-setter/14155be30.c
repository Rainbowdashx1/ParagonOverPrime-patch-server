// Entry: 14155be30
// Requested addresses: 14155be30
// Status: ok

/* WARNING: Globals starting with '_' overlap smaller symbols at the same address */

void FUN_14155be30(longlong *param_1)

{
  undefined *puVar1;
  uint uVar2;
  int iVar3;
  int iVar4;
  longlong lVar5;
  longlong lVar6;
  float *pfVar7;
  undefined **ppuVar8;
  uint uVar9;
  undefined *puVar10;
  undefined8 uVar11;
  int iVar12;
  longlong lVar13;
  bool bVar14;
  float fVar15;
  undefined1 auStack_138 [32];
  undefined1 uStack_118;
  undefined4 uStack_110;
  undefined *puStack_108;
  undefined8 uStack_100;
  undefined8 *puStack_f8;
  int iStack_f0;
  undefined1 auStack_e8 [8];
  undefined8 uStack_e0;
  undefined *puStack_d8;
  undefined **ppuStack_c8;
  undefined *puStack_b8;
  longlong *plStack_b0;
  undefined4 uStack_a8;
  undefined4 uStack_a4;
  undefined4 uStack_a0;
  undefined4 uStack_9c;
  undefined *puStack_98;
  undefined **ppuStack_88;
  undefined *puStack_78;
  longlong *plStack_70;
  undefined4 uStack_68;
  undefined4 uStack_64;
  undefined4 uStack_60;
  undefined4 uStack_5c;
  ulonglong uStack_58;
  
  uStack_58 = _DAT_146061e68 ^ (ulonglong)auStack_138;
  fVar15 = 0.0;
  puStack_108 = (undefined *)0x0;
  uStack_100 = 0;
  FUN_140813ba0(&puStack_108,0x32);
  iVar12 = (int)uStack_100 + 0x32;
  uStack_100 = CONCAT44(uStack_100._4_4_,iVar12);
  if (uStack_100._4_4_ < iVar12) {
    FUN_1408136b0(&puStack_108);
    iVar12 = (int)uStack_100;
  }
  puVar1 = puStack_108;
  FUN_141c6cfd0(puStack_108,&UNK_144b82ab0,100);
  lVar5 = FUN_14153d080(param_1);
  if (lVar5 != 0) {
    iVar3 = *(int *)(lVar5 + 0xc);
    if (iVar3 < _DAT_1461958d4) {
      uVar9 = iVar3 >> 0x1f & 0xffff;
      uVar2 = iVar3 + uVar9;
      lVar6 = *(longlong *)(_DAT_1461958c0 + (longlong)((int)uVar2 >> 0x10) * 8) +
              (longlong)(int)((uVar2 & 0xffff) - uVar9) * 0x18;
    }
    else {
      lVar6 = 0;
    }
    if (((*(uint *)(lVar6 + 8) >> 0x1d & 1) == 0) &&
       (*(int *)(lVar5 + 0x520) != *(int *)(lVar5 + 0x54c))) {
      if (iVar12 == 0) {
        puVar10 = &DAT_1444f7a80;
        iVar3 = 0;
      }
      else {
        iVar3 = iVar12 + -1;
        puVar10 = puVar1;
      }
      iVar3 = FUN_140805110(iVar3,puVar10);
      lVar6 = lVar5 + 0x550;
      if (*(longlong *)(lVar5 + 0x558) != 0) {
        lVar6 = *(longlong *)(lVar5 + 0x558);
      }
      iVar3 = *(int *)(lVar6 + ((longlong)*(int *)(lVar5 + 0x560) - 1U & (longlong)iVar3) * 4);
      if (iVar3 != -1) {
        lVar6 = *(longlong *)(lVar5 + 0x518);
        do {
          lVar13 = (longlong)iVar3 * 0x20;
          iVar4 = *(int *)(lVar6 + 8 + lVar13);
          if (iVar4 == iVar12) {
            if (1 < iVar4) {
              iVar4 = func_0x000141c73aa0(*(undefined8 *)(lVar6 + lVar13),puVar1);
              bVar14 = iVar4 == 0;
              goto LAB_14155bfab;
            }
LAB_14155bfc4:
            if (iVar3 != -1) {
              lVar13 = *(longlong *)(lVar5 + 0x518) + lVar13;
              pfVar7 = (float *)(lVar13 + 0x10);
              if (lVar13 == 0) {
                pfVar7 = (float *)0x0;
              }
              if (pfVar7 != (float *)0x0) {
                fVar15 = *pfVar7;
              }
            }
            break;
          }
          bVar14 = iVar12 + iVar4 == 1;
LAB_14155bfab:
          if (bVar14) goto LAB_14155bfc4;
          lVar6 = *(longlong *)(lVar5 + 0x518);
          iVar3 = *(int *)(lVar6 + 0x18 + lVar13);
        } while (iVar3 != -1);
      }
    }
  }
  if (puVar1 != (undefined *)0x0) {
    FUN_141ca4720(puVar1);
  }
  if (fVar15 <= 0.0) {
    FUN_14155bda0(param_1);
  }
  else {
    puStack_108 = (undefined *)0x0;
    ppuStack_88 = (undefined **)0x0;
    puStack_78 = &UNK_144501cc0;
    puStack_98 = &UNK_141526f80;
    plStack_70 = param_1;
    lVar5 = (**(code **)(*param_1 + 0x160))(param_1);
    if (*(longlong *)(lVar5 + 0x180) == 0) {
      uVar11 = *(undefined8 *)(lVar5 + 0x368);
    }
    else {
      uVar11 = *(undefined8 *)(*(longlong *)(lVar5 + 0x180) + 0xd0);
    }
    puStack_f8 = (undefined8 *)0x0;
    iStack_f0 = 0;
    FUN_141f88ac0(auStack_e8,0);
    uStack_e0 = 0;
    puStack_d8 = puStack_98;
    ppuStack_c8 = ppuStack_88;
    ppuStack_88 = (undefined **)0x0;
    puStack_b8 = puStack_78;
    plStack_b0 = plStack_70;
    uStack_a8 = uStack_68;
    uStack_a4 = uStack_64;
    uStack_a0 = uStack_60;
    uStack_9c = uStack_5c;
    puStack_98 = (undefined *)0x0;
    uStack_110 = 0xbf800000;
    uStack_118 = 0;
    FUN_1439f21d0(uVar11,&puStack_108,&puStack_f8,fVar15);
    if (puStack_d8 != (undefined *)0x0) {
      ppuVar8 = &puStack_b8;
      if (ppuStack_c8 != (undefined **)0x0) {
        ppuVar8 = ppuStack_c8;
      }
      (**(code **)(*ppuVar8 + 0x10))();
    }
    if ((iStack_f0 != 0) && (puStack_f8 != (undefined8 *)0x0)) {
      (**(code **)*puStack_f8)(puStack_f8,0);
      if (puStack_f8 != (undefined8 *)0x0) {
        puStack_f8 = (undefined8 *)FUN_141cb53c0(puStack_f8,0,0);
      }
      iStack_f0 = 0;
    }
    if ((iStack_f0 != 0) && (puStack_f8 != (undefined8 *)0x0)) {
      (**(code **)*puStack_f8)(puStack_f8,0);
      if (puStack_f8 != (undefined8 *)0x0) {
        puStack_f8 = (undefined8 *)FUN_141cb53c0(puStack_f8,0,0);
      }
      iStack_f0 = 0;
    }
    if (puStack_f8 != (undefined8 *)0x0) {
      FUN_141ca4720();
    }
    if (puStack_98 != (undefined *)0x0) {
      ppuVar8 = &puStack_78;
      if (ppuStack_88 != (undefined **)0x0) {
        ppuVar8 = ppuStack_88;
      }
      (**(code **)(*ppuVar8 + 0x10))();
    }
  }
  FUN_1443f1b00(uStack_58 ^ (ulonglong)auStack_138);
  return;
}


