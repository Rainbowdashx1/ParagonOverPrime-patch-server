// Entry: 141a3d150
// Requested addresses: 141a3d150
// Status: ok

/* WARNING: Globals starting with '_' overlap smaller symbols at the same address */

void FUN_141a3d150(longlong param_1)

{
  longlong *plVar1;
  undefined8 uVar2;
  undefined1 *puVar3;
  undefined4 uVar4;
  int iVar5;
  uint uVar6;
  int iVar7;
  uint *puVar8;
  longlong lVar9;
  byte bVar10;
  uint uVar11;
  ulonglong uVar12;
  undefined1 **ppuVar13;
  ulonglong uVar14;
  undefined *puVar15;
  undefined1 ***pppuVar16;
  longlong lVar17;
  undefined1 ***pppuVar18;
  undefined8 *puVar19;
  ulonglong uVar20;
  undefined1 ***pppuVar21;
  longlong lVar22;
  bool bVar23;
  undefined1 auStack_188 [32];
  int iStack_168;
  undefined8 uStack_160;
  undefined1 auStack_158 [8];
  undefined8 uStack_150;
  uint *puStack_148;
  int iStack_140;
  uint uStack_13c;
  uint uStack_138;
  undefined4 uStack_134;
  undefined1 ***pppuStack_130;
  int iStack_128;
  undefined1 **ppuStack_120;
  int iStack_118;
  undefined4 uStack_114;
  undefined1 *puStack_110;
  longlong *plStack_108;
  undefined4 uStack_100;
  uint uStack_fc;
  uint *puStack_f8;
  undefined8 uStack_f0;
  undefined8 uStack_e8;
  longlong lStack_e0;
  undefined1 ***pppuStack_d8;
  int iStack_d0;
  undefined4 uStack_cc;
  longlong lStack_c8;
  longlong lStack_c0;
  int iStack_b8;
  longlong *plStack_b0;
  undefined8 uStack_a8;
  uint *puStack_a0;
  uint uStack_98;
  uint uStack_94;
  undefined8 uStack_90;
  longlong lStack_88;
  int iStack_80;
  int iStack_7c;
  uint auStack_78 [4];
  uint *puStack_68;
  uint uStack_60;
  undefined4 uStack_5c;
  int iStack_58;
  int iStack_54;
  uint auStack_50 [2];
  uint *puStack_48;
  uint uStack_40;
  ulonglong uStack_38;
  
  uStack_38 = _DAT_146061e68 ^ (ulonglong)auStack_188;
  lStack_c8 = param_1;
  puStack_110 = (undefined1 *)FUN_1414e04a0();
  plVar1 = *(longlong **)(puStack_110 + 0xb0);
  FUN_1414dbbd0(puStack_110,&lStack_c0);
  lStack_e0 = 0;
  pppuStack_d8 = (undefined1 ***)0x0;
  iVar7 = (int)plVar1[1];
  lVar17 = *plVar1;
  iStack_d0 = iVar7;
  if (iVar7 == 0) {
    uStack_cc = 0;
  }
  else {
    iStack_128 = iVar7;
    FUN_140813260(&pppuStack_d8,iVar7,0);
    lVar22 = (longlong)pppuStack_d8 + (8 - lVar17);
    lVar9 = (longlong)pppuStack_d8 + (0xc - lVar17);
    lVar17 = lVar17 - (longlong)pppuStack_d8;
    pppuVar16 = pppuStack_d8;
    do {
      *pppuVar16 = (undefined1 **)0x0;
      puVar19 = (undefined8 *)(lVar17 + (longlong)pppuVar16);
      iVar5 = *(int *)(puVar19 + 1);
      uVar2 = *puVar19;
      *(int *)((longlong)puVar19 + lVar22) = iVar5;
      pppuStack_130 = pppuVar16;
      if (iVar5 == 0) {
        *(undefined4 *)(lVar9 + (longlong)puVar19) = 0;
      }
      else {
        FUN_1408132f0(pppuVar16,iVar5,0);
        func_0x0001443f7454(*pppuVar16,uVar2);
      }
      pppuVar16 = pppuVar16 + 2;
      iVar7 = iVar7 + -1;
    } while (iVar7 != 0);
  }
  puVar3 = puStack_110;
  lStack_88 = 0;
  iStack_80 = 0;
  iStack_7c = 0;
  puStack_68 = (uint *)0x0;
  uStack_60 = 0;
  uStack_5c = 0x80;
  iStack_58 = -1;
  iStack_54 = 0;
  puStack_48 = (uint *)0x0;
  uStack_40 = 0;
  pppuVar21 = pppuStack_d8 + (longlong)iStack_d0 * 2;
  iStack_128 = iStack_d0;
  for (pppuVar16 = pppuStack_d8; pppuVar16 != pppuVar21; pppuVar16 = pppuVar16 + 2) {
    pppuStack_130 = &ppuStack_120;
    ppuStack_120 = (undefined1 **)0x0;
    iStack_118 = *(int *)(pppuVar16 + 1);
    lVar17 = (longlong)iStack_118;
    ppuVar13 = *pppuVar16;
    if (iStack_118 == 0) {
      uStack_114 = 0;
    }
    else {
      FUN_1408132f0(&ppuStack_120,iStack_118,0);
      func_0x0001443f7454(ppuStack_120,ppuVar13,lVar17 * 2);
    }
    iVar7 = iStack_118;
    ppuVar13 = ppuStack_120;
    pppuStack_130 = (undefined1 ***)&uStack_150;
    uStack_150 = (undefined1 **)0x0;
    puStack_148 = (uint *)CONCAT44(puStack_148._4_4_,iStack_118);
    if (iStack_118 == 0) {
      puStack_148 = (uint *)0x0;
    }
    else {
      FUN_1408132f0(&uStack_150,iStack_118,0);
      func_0x0001443f7454(uStack_150,ppuVar13,(longlong)iVar7 * 2);
    }
    uVar4 = FUN_141503e70(puVar3,&uStack_150);
    iVar5 = iStack_58;
    iVar7 = iStack_80;
    if (iStack_54 == 0) {
      iStack_80 = iStack_80 + 1;
      if (iStack_7c < iStack_80) {
        FUN_140863af0(&lStack_88,iVar7);
      }
      iVar5 = FUN_140806c80(auStack_78,1);
      bVar10 = (byte)iVar5 & 0x1f;
      if (iVar5 < 0) {
        iVar5 = iVar5 + 0x1f;
        bVar10 = bVar10 - 0x20;
      }
      puVar8 = auStack_78;
      if (puStack_68 != (uint *)0x0) {
        puVar8 = puStack_68;
      }
      puVar8[iVar5 >> 5] = puVar8[iVar5 >> 5] & ~(1 << (bVar10 & 0x1f));
    }
    else {
      iStack_58 = *(int *)((longlong)iStack_58 * 0x20 + 4 + lStack_88);
      iStack_54 = iStack_54 + -1;
      iVar7 = iVar5;
      if (iStack_54 != 0) {
        *(undefined4 *)((longlong)iStack_58 * 0x20 + lStack_88) = 0xffffffff;
      }
    }
    puVar8 = auStack_78;
    if (puStack_68 != (uint *)0x0) {
      puVar8 = puStack_68;
    }
    iVar5 = iVar7;
    if (iVar7 < 0) {
      iVar5 = iVar7 + 0x1f;
    }
    puVar8[iVar5 >> 5] = puVar8[iVar5 >> 5] | 1 << ((byte)iVar7 & 0x1f);
    pppuVar18 = (undefined1 ***)((longlong)iVar7 * 0x20 + lStack_88);
    if (pppuVar18 == (undefined1 ***)0x0) {
      pppuVar18 = (undefined1 ***)0x0;
    }
    else {
      *pppuVar18 = (undefined1 **)0x0;
      pppuVar18[1] = (undefined1 **)0x0;
      pppuStack_130 = pppuVar18;
      if ((iStack_118 != 0) && (iVar5 = iStack_118 + -1, iVar5 != 0)) {
        if (0 < iVar5) {
          FUN_140813ba0(pppuVar18,iStack_118);
        }
        FUN_141c42e00(pppuVar18,ppuStack_120,iVar5);
      }
      *(undefined4 *)(pppuVar18 + 2) = uVar4;
      *(undefined4 *)(pppuVar18 + 3) = 0xffffffff;
    }
    iVar5 = 0;
    if (*(int *)(pppuVar18 + 1) == 0) {
      ppuVar13 = (undefined1 **)&DAT_1444f7a80;
    }
    else {
      iVar5 = *(int *)(pppuVar18 + 1) + -1;
      ppuVar13 = *pppuVar18;
    }
    uVar4 = FUN_140805110(iVar5,ppuVar13);
    uStack_160 = 0;
    iStack_168 = iVar7;
    FUN_140e63540(&lStack_88,&puStack_110,uVar4,pppuVar18);
    if (ppuStack_120 != (undefined1 **)0x0) {
      FUN_141ca4720();
    }
  }
  uVar12 = 0;
  auStack_158[0] = 0;
  puStack_110 = auStack_158;
  ppuStack_120 = &puStack_110;
  if (0 < iStack_80 - iStack_54) {
    FUN_140d4e730(&lStack_88);
    pppuStack_130 = &ppuStack_120;
    FUN_1419c3d30(lStack_88,iStack_80 - iStack_54,auStack_158[0],&pppuStack_130);
  }
  if (puStack_48 != (uint *)0x0) {
    puStack_48 = (uint *)FUN_141cb53c0(puStack_48,0,0);
  }
  uVar11 = uStack_40;
  uVar20 = (ulonglong)uStack_40;
  if (uStack_40 == 0) goto LAB_141a3d717;
  if (uStack_40 < 2) {
    if (puStack_48 != (uint *)0x0) {
      lVar17 = 0;
      goto LAB_141a3d543;
    }
  }
  else {
    lVar17 = (longlong)(int)uStack_40 << 2;
    if (puStack_48 == (uint *)0x0) {
      puVar8 = (uint *)0x0;
    }
    else {
LAB_141a3d543:
      puVar8 = puStack_48;
    }
    puStack_48 = (uint *)FUN_141cb53c0(puVar8,lVar17,0);
  }
  if (0 < (int)uVar11) {
    uVar14 = uVar12;
    do {
      puVar8 = auStack_50;
      if (puStack_48 != (uint *)0x0) {
        puVar8 = puStack_48;
      }
      puVar8[(longlong)(int)(uStack_40 - 1) & uVar14] = 0xffffffff;
      uVar14 = uVar14 + 1;
      uVar20 = uVar20 - 1;
    } while (uVar20 != 0);
  }
  uStack_150 = (undefined1 **)0x100000000;
  puStack_148 = auStack_78;
  uStack_13c = 0;
  uStack_138 = 0;
  if (uStack_60 != 0) {
    puVar8 = auStack_78;
    if (puStack_68 != (uint *)0x0) {
      puVar8 = puStack_68;
    }
    uVar11 = *puVar8;
    uVar20 = uVar12;
    while (uVar11 == 0) {
      iVar7 = (int)uVar12;
      uVar12 = (ulonglong)(iVar7 + 1U);
      uStack_150._4_4_ = (uint)((ulonglong)uStack_150 >> 0x20);
      uStack_150 = (undefined1 **)CONCAT44(uStack_150._4_4_,iVar7 + 1U);
      uStack_138 = (int)uVar20 + 0x20;
      uVar20 = (ulonglong)uStack_138;
      if ((int)((uStack_60 - 1) + ((int)(uStack_60 - 1) >> 0x1f & 0x1fU)) >> 5 <= iVar7) {
        uVar12 = (ulonglong)uStack_60;
        goto LAB_141a3d63a;
      }
      uVar11 = puVar8[(longlong)iVar7 + 1];
    }
    uVar11 = uVar11 - 1 & uVar11 ^ uVar11;
    uStack_150 = (undefined1 **)CONCAT44(uVar11,(undefined4)uStack_150);
    uVar12 = (ulonglong)uVar11 * 2 | 1;
    lVar17 = 0x3f;
    if (uVar12 != 0) {
      for (; uVar12 >> lVar17 == 0; lVar17 = lVar17 + -1) {
      }
    }
    uVar11 = (int)uVar20 + -1 + (int)lVar17;
    uVar12 = (ulonglong)uVar11;
    if ((int)uStack_60 < (int)uVar11) {
      uVar12 = (ulonglong)uStack_60;
    }
LAB_141a3d63a:
    uStack_13c = (uint)uVar12;
  }
  iStack_140 = 0xffffffff;
  uStack_100 = (undefined4)uStack_150;
  uStack_fc = uStack_150._4_4_;
  uStack_f0 = CONCAT44(uStack_13c,0xffffffff);
  uStack_e8 = CONCAT44(uStack_134,uStack_138);
  plStack_108 = &lStack_88;
  puStack_f8 = puStack_148;
  if ((int)uVar12 < (int)uStack_60) {
    uVar11 = uStack_13c;
    while( true ) {
      puVar19 = (undefined8 *)((longlong)(int)uVar11 * 0x20 + *plStack_108);
      if (*(int *)(puVar19 + 1) == 0) {
        iVar7 = 0;
        puVar15 = &DAT_1444f7a80;
      }
      else {
        iVar7 = *(int *)(puVar19 + 1) + -1;
        puVar15 = (undefined *)*puVar19;
      }
      uVar6 = FUN_140805110(iVar7,puVar15);
      uVar6 = uStack_40 - 1 & uVar6;
      *(uint *)((longlong)puVar19 + 0x1c) = uVar6;
      puVar8 = auStack_50;
      if (puStack_48 != (uint *)0x0) {
        puVar8 = puStack_48;
      }
      *(uint *)(puVar19 + 3) = puVar8[(int)(uStack_40 - 1 & uVar6)];
      puVar8 = auStack_50;
      if (puStack_48 != (uint *)0x0) {
        puVar8 = puStack_48;
      }
      puVar8[(int)(uStack_40 - 1 & uVar6)] = uVar11;
      uStack_f0 = CONCAT44(uStack_f0._4_4_,(uint)uStack_f0 & ~uStack_fc);
      FUN_14080a650(&uStack_100);
      if ((int)puStack_f8[6] <= (int)uStack_f0._4_4_) break;
      uVar11 = uStack_f0._4_4_;
    }
  }
LAB_141a3d717:
  lVar17 = lStack_c8;
  (**(code **)(**(longlong **)(lStack_c8 + 0x2b8) + 0x2d0))();
  uVar11 = uStack_60;
  uStack_150 = (undefined1 **)0x100000000;
  puStack_148 = auStack_78;
  uStack_13c = 0;
  uStack_138 = 0;
  if (uStack_60 != 0) {
    puVar8 = auStack_78;
    if (puStack_68 != (uint *)0x0) {
      puVar8 = puStack_68;
    }
    uVar6 = *puVar8;
    iVar7 = 0;
    uStack_138 = 0;
    while (uVar6 == 0) {
      uStack_150._4_4_ = (uint)((ulonglong)uStack_150 >> 0x20);
      uStack_150 = (undefined1 **)CONCAT44(uStack_150._4_4_,iVar7 + 1);
      uStack_138 = uStack_138 + 0x20;
      if ((int)((uStack_60 - 1) + ((int)(uStack_60 - 1) >> 0x1f & 0x1fU)) >> 5 <= iVar7) {
        uStack_13c = uStack_60;
        goto LAB_141a3d7ce;
      }
      uVar6 = puVar8[(longlong)iVar7 + 1];
      iVar7 = iVar7 + 1;
    }
    uVar6 = uVar6 - 1 & uVar6 ^ uVar6;
    uStack_150 = (undefined1 **)CONCAT44(uVar6,(undefined4)uStack_150);
    uVar12 = (ulonglong)uVar6 * 2 | 1;
    lVar22 = 0x3f;
    if (uVar12 != 0) {
      for (; uVar12 >> lVar22 == 0; lVar22 = lVar22 + -1) {
      }
    }
    uStack_13c = uStack_138 + -1 + (int)lVar22;
    if ((int)uStack_60 < (int)uStack_13c) {
      uStack_13c = uStack_60;
    }
  }
LAB_141a3d7ce:
  uStack_a8 = uStack_150;
  ppuVar13 = uStack_a8;
  uStack_f0._0_4_ = 0xffffffff;
  uStack_f0._4_4_ = uStack_13c;
  uStack_e8 = CONCAT44(uStack_134,uStack_138);
  uStack_a8._0_4_ = SUB84(uStack_150,0);
  uStack_a8._4_4_ = (uint)((ulonglong)uStack_150 >> 0x20);
  uStack_100 = (undefined4)uStack_a8;
  uStack_fc = uStack_a8._4_4_;
  iStack_140 = -1 << ((byte)uStack_60 & 0x1f);
  uStack_13c = uStack_60;
  lVar22 = lStack_e0;
  plStack_108 = &lStack_88;
  puStack_f8 = puStack_148;
  plStack_b0 = &lStack_88;
  uStack_a8 = ppuVar13;
  puStack_a0 = puStack_148;
  uStack_90 = uStack_e8;
  uStack_98 = (uint)uStack_f0;
  uStack_94 = uStack_f0._4_4_;
  do {
    iVar7 = iStack_128;
    if (((uStack_f0._4_4_ == uVar11) && (puStack_f8 == auStack_78)) && (plStack_108 == &lStack_88))
    {
      lStack_e0 = lVar22;
      if (lVar22 != 0) {
        FUN_1415afd70(lVar22,CONCAT71((int7)((ulonglong)&lStack_88 >> 8),1));
      }
      uStack_40 = 0;
      if (puStack_48 != (uint *)0x0) {
        FUN_141ca4720();
      }
      FUN_14149a9a0(&lStack_88,0);
      if (puStack_68 != (uint *)0x0) {
        FUN_141ca4720();
      }
      pppuVar16 = pppuStack_d8;
      pppuVar21 = pppuStack_d8;
      if (lStack_88 != 0) {
        FUN_141ca4720();
        pppuVar16 = pppuStack_d8;
        pppuVar21 = pppuStack_d8;
      }
      for (; pppuVar18 = pppuStack_d8, iVar7 != 0; iVar7 = iVar7 + -1) {
        pppuStack_d8 = pppuVar21;
        if (*pppuVar16 != (undefined1 **)0x0) {
          FUN_141ca4720();
        }
        pppuVar16 = pppuVar16 + 2;
        pppuVar21 = pppuStack_d8;
        pppuStack_d8 = pppuVar18;
      }
      bVar23 = pppuStack_d8 != (undefined1 ***)0x0;
      pppuStack_d8 = pppuVar21;
      if (bVar23) {
        FUN_141ca4720(pppuVar18);
      }
      if (lStack_c0 != 0) {
        FUN_141ca4720();
      }
      FUN_1443f1b00(uStack_38 ^ (ulonglong)auStack_188);
      return;
    }
    puVar19 = (undefined8 *)((longlong)(int)uStack_f0._4_4_ * 0x20 + *plStack_108);
    uVar2 = *(undefined8 *)(lVar17 + 0x2b8);
    lVar17 = FUN_141585850(uVar2);
    FUN_141579d00(uVar2,lVar17);
    if (lVar17 != 0) {
      lVar9 = FUN_141abc610();
      if ((*(int *)(lVar9 + 0x38) <= *(int *)(*(longlong *)(lVar17 + 0x10) + 0x38)) &&
         (*(longlong *)
           (*(longlong *)(*(longlong *)(lVar17 + 0x10) + 0x30) +
           (longlong)*(int *)(lVar9 + 0x38) * 8) == lVar9 + 0x30)) {
        pppuStack_130 = (undefined1 ***)&uStack_150;
        uStack_150 = (undefined1 **)0x0;
        iVar7 = *(int *)(puVar19 + 1);
        uVar2 = *puVar19;
        puStack_148 = (uint *)CONCAT44(puStack_148._4_4_,iVar7);
        if (iVar7 == 0) {
          puStack_148 = (uint *)0x0;
        }
        else {
          FUN_1408132f0(&uStack_150,iVar7,0);
          func_0x0001443f7454(uStack_150,uVar2,(longlong)iVar7 * 2);
        }
        FUN_141a2f680(lVar17,&uStack_150,*(undefined4 *)(puVar19 + 2),1);
        iVar7 = *(int *)(puVar19 + 1);
        if (iVar7 == iStack_b8) {
          if (1 < iVar7) {
            iVar7 = func_0x000141c73aa0(*puVar19,lStack_c0);
            bVar23 = iVar7 == 0;
            goto LAB_141a3d929;
          }
LAB_141a3d930:
          lVar22 = lVar17;
        }
        else {
          bVar23 = iVar7 + iStack_b8 == 1;
LAB_141a3d929:
          if (bVar23) goto LAB_141a3d930;
        }
        FUN_1415afd70(lVar17,0);
        FUN_1415afe00(lVar17,0);
      }
    }
    uStack_f0._0_4_ = (uint)uStack_f0 & ~uStack_fc;
    FUN_14080a650(&uStack_100);
    lVar17 = lStack_c8;
  } while( true );
}


