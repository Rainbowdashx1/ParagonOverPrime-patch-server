// Requested: 141674ac0
// Entry: 141674ac0
// End: 141674fba
// Status: ok

/* WARNING: Globals starting with '_' overlap smaller symbols at the same address */

void FUN_141674ac0(longlong param_1)

{
  char cVar1;
  uint uVar2;
  undefined4 uVar3;
  float fVar4;
  longlong lVar5;
  undefined8 uVar6;
  longlong *plVar7;
  byte bVar8;
  uint uVar9;
  longlong *plVar10;
  longlong lVar11;
  longlong **pplVar12;
  undefined8 **ppuVar13;
  char cVar14;
  undefined8 *puVar15;
  ulonglong uVar16;
  int iVar17;
  float fVar18;
  undefined1 *puVar19;
  int iVar20;
  int iVar21;
  ulonglong *puStackX_8;
  undefined8 *puStackX_10;
  undefined1 auStack_208 [32];
  float fStack_1e8;
  undefined8 uStack_1e0;
  undefined8 **ppuStack_1d8;
  int iStack_1d0;
  undefined4 uStack_1cc;
  longlong **pplStack_1c8;
  undefined8 **ppuStack_1c0;
  longlong *plStack_1b8;
  undefined8 uStack_1b0;
  longlong *plStack_1a8;
  undefined1 auStack_1a0 [4];
  undefined1 auStack_19c [4];
  longlong lStack_198;
  longlong **pplStack_190;
  longlong *plStack_188;
  undefined8 uStack_180;
  undefined8 uStack_168;
  undefined8 uStack_160;
  undefined8 uStack_158;
  undefined8 uStack_148;
  undefined4 uStack_140;
  undefined8 *puStack_138;
  undefined8 uStack_130;
  undefined8 uStack_118;
  undefined8 uStack_110;
  undefined8 uStack_108;
  undefined8 uStack_f8;
  undefined4 uStack_f0;
  longlong lStack_e8;
  undefined8 uStack_e0;
  undefined1 auStack_d8 [16];
  undefined1 *puStack_c8;
  undefined4 uStack_c0;
  undefined4 uStack_bc;
  undefined8 uStack_b8;
  undefined8 uStack_b0;
  longlong lStack_a8;
  ulonglong uStack_a0;
  longlong *plStack_98;
  undefined8 uStack_90;
  undefined1 auStack_88 [16];
  undefined1 *puStack_78;
  undefined4 uStack_70;
  undefined4 uStack_6c;
  float fStack_68;
  int iStack_64;
  longlong lStack_58;
  undefined4 uStack_50;
  ulonglong uStack_48;
  
  plVar10 = *(longlong **)(*(longlong *)(param_1 + 0x118) + 0x238);
  plVar7 = plVar10 + *(int *)(*(longlong *)(param_1 + 0x118) + 0x240);
  do {
    if (plVar10 == plVar7) {
      cVar14 = '\x01';
      uStack_e0 = (undefined1 *)0x141674c23;
      cVar1 = FUN_14168afc0(param_1);
      if (cVar1 != '\0') {
        uStack_e0 = (undefined1 *)0x141674c47;
        FUN_14165b5c0(*(undefined8 *)(param_1 + 0x300),*(undefined4 *)(param_1 + 0x308),
                      (ulonglong)puStackX_8 & 0xff,&puStackX_8);
        uStack_e0 = (undefined1 *)0x141674c63;
        FUN_14165b5c0(*(undefined8 *)(param_1 + 0x310),*(undefined4 *)(param_1 + 0x318),
                      (ulonglong)puStackX_8 & 0xff,&puStackX_8);
        plVar7 = (longlong *)(param_1 + 600);
        iVar20 = *(int *)(param_1 + 0x260);
        if (iVar20 != 0) {
          puVar15 = (undefined8 *)(*plVar7 + 8);
          do {
            iVar17 = *(int *)(puVar15 + 1);
            plVar10 = (longlong *)*puVar15;
            if (iVar17 != 0) {
              do {
                if (*plVar10 != 0) {
                  uStack_e0 = (undefined1 *)0x141674c9d;
                  FUN_141ca4720();
                }
                plVar10 = plVar10 + 3;
                iVar17 = iVar17 + -1;
              } while (iVar17 != 0);
              plVar10 = (longlong *)*puVar15;
            }
            if (plVar10 != (longlong *)0x0) {
              uStack_e0 = (undefined1 *)0x141674cb7;
              FUN_141ca4720(plVar10);
            }
            puVar15 = puVar15 + 3;
            iVar20 = iVar20 + -1;
          } while (iVar20 != 0);
        }
        *(undefined4 *)(param_1 + 0x260) = 0;
        iVar20 = 0;
        iVar17 = 0;
        if (*(int *)(param_1 + 0x264) != 0) {
          uStack_e0 = (undefined1 *)0x141674cdb;
          FUN_140813840(plVar7,0);
          iVar20 = *(int *)(param_1 + 0x260);
          iVar17 = *(int *)(param_1 + 0x264);
        }
        uStack_b0 = 0;
        lStack_a8 = 0;
        uStack_b8._0_2_ = 0x102;
        *(int *)(param_1 + 0x260) = iVar20 + 1;
        if (iVar17 < iVar20 + 1) {
          uStack_e0 = &LAB_141674d0c;
          FUN_140813470(plVar7,iVar20);
        }
        lVar11 = *plVar7;
        *(undefined2 *)(lVar11 + (longlong)iVar20 * 0x18) = 0x102;
        puStackX_10 = (undefined8 *)(lVar11 + 8 + (longlong)iVar20 * 0x18);
        *puStackX_10 = 0;
        puStackX_10[1] = 0;
        uStack_b0 = 0;
        lStack_a8 = 0;
        uStack_b8._0_2_ = 0x201;
        iVar20 = *(int *)(param_1 + 0x260);
        *(int *)(param_1 + 0x260) = iVar20 + 1;
        if (*(int *)(param_1 + 0x264) < iVar20 + 1) {
          uStack_e0 = &LAB_141674d58;
          FUN_140813470(plVar7,iVar20);
        }
        lVar11 = *plVar7;
        *(undefined2 *)(lVar11 + (longlong)iVar20 * 0x18) = 0x201;
        puStackX_10 = (undefined8 *)(lVar11 + 8 + (longlong)iVar20 * 0x18);
        *puStackX_10 = 0;
        puStackX_10[1] = 0;
        uStack_b0 = 0;
        lStack_a8 = 0;
        uStack_b8._0_2_ = 0x301;
        iVar20 = *(int *)(param_1 + 0x260);
        *(int *)(param_1 + 0x260) = iVar20 + 1;
        if (*(int *)(param_1 + 0x264) < iVar20 + 1) {
          uStack_e0 = &LAB_141674da1;
          FUN_140813470(plVar7,iVar20);
        }
        lVar11 = *plVar7;
        *(undefined2 *)(lVar11 + (longlong)iVar20 * 0x18) = 0x301;
        puStackX_10 = (undefined8 *)(lVar11 + 8 + (longlong)iVar20 * 0x18);
        *puStackX_10 = 0;
        puStackX_10[1] = 0;
        uStack_b0 = 0;
        lStack_a8 = 0;
        uStack_b8 = CONCAT62(uStack_b8._2_6_,0x402);
        iVar20 = *(int *)(param_1 + 0x260);
        *(int *)(param_1 + 0x260) = iVar20 + 1;
        if (*(int *)(param_1 + 0x264) < iVar20 + 1) {
          uStack_e0 = &LAB_141674dea;
          FUN_140813470(plVar7,iVar20);
        }
        lVar11 = *plVar7;
        *(undefined2 *)(lVar11 + (longlong)iVar20 * 0x18) = 0x402;
        puStackX_10 = (undefined8 *)(lVar11 + ((longlong)iVar20 * 3 + 1) * 8);
        *puStackX_10 = 0;
        puStackX_10[1] = 0;
        uStack_e0 = (undefined1 *)0x141674e19;
        FUN_14165f040(param_1 + 0x268,*plVar7);
        uStack_e0 = (undefined1 *)0x141674e29;
        uVar6 = FUN_14165bcf0(&uStack_b8,param_1 + 0x268);
        uStack_e0 = (undefined1 *)0x141674e34;
        FUN_141bbdea0(param_1,uVar6);
        uStack_e0 = (undefined1 *)0x141674e3f;
        FUN_141bbdba0(param_1,plVar7);
        uStack_e0 = (undefined1 *)0x141674e5b;
        FUN_14165bcf0(&uStack_a0,*plVar7 + (longlong)(*(int *)(param_1 + 0x260) + -1) * 0x18);
        cVar14 = '\x03' - (char)uStack_a0;
        plVar7 = plStack_98;
        for (iVar20 = (int)(float)uStack_90; iVar20 != 0; iVar20 = iVar20 + -1) {
          if (*plVar7 != 0) {
            uStack_e0 = (undefined1 *)0x141674e7d;
            FUN_141ca4720();
          }
          plVar7 = plVar7 + 3;
        }
        if (plStack_98 != (longlong *)0x0) {
          uStack_e0 = (undefined1 *)0x141674e98;
          FUN_141ca4720(plStack_98);
        }
      }
      *(char *)(param_1 + 0x2ca) = cVar14;
      puStackX_8 = &uStack_a0;
      puStackX_10 = &uStack_b8;
      uStack_a0 = 0;
      iVar20 = *(int *)(param_1 + 0x318);
      uVar6 = *(undefined8 *)(param_1 + 0x310);
      plStack_98 = (longlong *)CONCAT44(plStack_98._4_4_,iVar20);
      if (iVar20 == 0) {
        plStack_98 = (longlong *)0x0;
      }
      else {
        uStack_e0 = (undefined1 *)0x141674edd;
        FUN_140863300(&uStack_a0,iVar20,0);
        uStack_e0 = (undefined1 *)0x141674ef0;
        func_0x0001443f7454(uStack_a0,uVar6,(longlong)iVar20 << 3);
      }
      uStack_b8 = 0;
      iVar20 = *(int *)(param_1 + 0x308);
      uVar6 = *(undefined8 *)(param_1 + 0x300);
      uStack_b0 = CONCAT44(uStack_b0._4_4_,iVar20);
      if (iVar20 == 0) {
        uStack_b0 = 0;
      }
      else {
        uStack_e0 = (undefined1 *)0x141674f1e;
        FUN_140863300(&uStack_b8,iVar20,0);
        uStack_e0 = (undefined1 *)0x141674f31;
        func_0x0001443f7454(uStack_b8,uVar6,(longlong)iVar20 << 3);
      }
      uStack_e0 = (undefined1 *)0x141674f46;
      FUN_14143bf80(param_1 + 0x2a0,&uStack_b8,&uStack_a0);
      *(undefined1 *)(param_1 + 0x2a0) = 1;
      *(undefined2 *)(param_1 + 0x2c8) = 0;
      uStack_e0 = (undefined1 *)0x141674f68;
      uVar6 = FUN_14165bdd0(auStack_88,param_1 + 0x2a0);
      uStack_e0 = (undefined1 *)0x141674f73;
      FUN_141bbdc70(param_1,uVar6);
      uStack_e0 = (undefined1 *)0x141674f7b;
      cVar1 = FUN_14168afc0(param_1);
      uVar3 = 0x14;
      if (cVar1 != '\0') {
        uVar3 = 0x1e;
      }
      uStack_e0 = (undefined1 *)0x141674f99;
      FUN_141668260(param_1,uVar3,0xffffffff);
      uStack_48 = _DAT_146061e68 ^ (ulonglong)auStack_208;
      lStack_198 = param_1;
      if (*(byte *)(param_1 + 0x1f8) < 100) {
        lStack_e8 = 0;
        uStack_e0 = (undefined1 *)0x0;
        puStack_c8 = (undefined1 *)0x0;
        uStack_c0 = 0;
        uStack_bc = 0x80;
        uStack_b8 = 0xffffffff;
        lStack_a8 = 0;
        uStack_a0 = uStack_a0 & 0xffffffff00000000;
        plStack_98 = (longlong *)0x0;
        uStack_90 = 0;
        puStack_78 = (undefined1 *)0x0;
        uStack_70 = 0;
        uStack_6c = 0x80;
        fStack_68 = -NAN;
        iStack_64 = 0;
        lStack_58 = 0;
        uStack_50 = 0;
        plStack_1b8 = (longlong *)0x0;
        iVar20 = 0;
        uStack_1b0 = 0;
        iVar17 = 0;
        plVar7 = *(longlong **)(*(longlong *)(param_1 + 0x118) + 0x238);
        plVar10 = plVar7 + *(int *)(*(longlong *)(param_1 + 0x118) + 0x240);
        plStack_1a8 = plVar10;
        if (plVar7 != plVar10) {
          do {
            lVar11 = *plVar7;
            if (lVar11 != 0) {
              lVar5 = FUN_141aef960();
              if ((((*(int *)(lVar5 + 0x38) <= *(int *)(*(longlong *)(lVar11 + 0x10) + 0x38)) &&
                   (*(longlong *)
                     (*(longlong *)(*(longlong *)(lVar11 + 0x10) + 0x30) +
                     (longlong)*(int *)(lVar5 + 0x38) * 8) == lVar5 + 0x30)) &&
                  (*(char *)(lVar11 + 0x45a) == '\0')) &&
                 (((*(byte *)(lVar11 + 0x22a) & 4) == 0 && (1 < *(int *)(lVar11 + 0x330))))) {
                pplStack_1c8 = (longlong **)&ppuStack_1d8;
                ppuStack_1d8 = (undefined8 **)0x0;
                iStack_1d0 = *(int *)(lVar11 + 0x330);
                lVar5 = (longlong)iStack_1d0;
                uVar6 = *(undefined8 *)(lVar11 + 0x328);
                if (iStack_1d0 == 0) {
                  uStack_1cc = 0;
                }
                else {
                  FUN_1408132f0(&ppuStack_1d8,iStack_1d0,0);
                  func_0x0001443f7454(ppuStack_1d8,uVar6,lVar5 * 2);
                }
                if (*(char *)(lVar11 + 0x459) == '\0') {
                  if ((*(byte *)(lVar11 + 0x22a) & 8) == 0) {
                    if (*(char *)(lVar11 + 0x5dc) == '\0') {
                      ppuStack_1c0 = (undefined8 **)0x0;
                      if (uStack_b8._4_4_ == 0) {
                        fVar18 = (float)uStack_e0;
                        uVar16 = (ulonglong)uStack_e0 & 0xffffffff;
                        iVar17 = (int)(float)uStack_e0 + 1;
                        uStack_e0 = (undefined1 *)CONCAT44(uStack_e0._4_4_,iVar17);
                        if (uStack_e0._4_4_ < iVar17) {
                          FUN_140863af0(&lStack_e8,uVar16);
                        }
                        iVar17 = FUN_140806c80(auStack_d8,1);
                        bVar8 = (byte)iVar17 & 0x1f;
                        if (iVar17 < 0) {
                          iVar17 = iVar17 + 0x1f;
                          bVar8 = bVar8 - 0x20;
                        }
                        puVar19 = auStack_d8;
                        if (puStack_c8 != (undefined1 *)0x0) {
                          puVar19 = puStack_c8;
                        }
                        *(uint *)(puVar19 + (longlong)(iVar17 >> 5) * 4) =
                             *(uint *)(puVar19 + (longlong)(iVar17 >> 5) * 4) &
                             ~(1 << (bVar8 & 0x1f));
                      }
                      else {
                        fVar18 = (float)uStack_b8;
                        iVar17 = *(int *)((longlong)(int)(float)uStack_b8 * 0x20 + 4 + lStack_e8);
                        uStack_b8._4_4_ = uStack_b8._4_4_ + -1;
                        uStack_b8 = CONCAT44(uStack_b8._4_4_,iVar17);
                        if (uStack_b8._4_4_ != 0) {
                          *(undefined4 *)((longlong)iVar17 * 0x20 + lStack_e8) = 0xffffffff;
                        }
                      }
                      ppuVar13 = ppuStack_1d8;
                      puVar19 = auStack_d8;
                      if (puStack_c8 != (undefined1 *)0x0) {
                        puVar19 = puStack_c8;
                      }
                      fVar4 = fVar18;
                      if ((int)fVar18 < 0) {
                        fVar4 = (float)((int)fVar18 + 0x1f);
                      }
                      *(uint *)(puVar19 + (longlong)((int)fVar4 >> 5) * 4) =
                           *(uint *)(puVar19 + (longlong)((int)fVar4 >> 5) * 4) |
                           1 << (SUB41(fVar18,0) & 0x1f);
                      pplVar12 = (longlong **)((longlong)(int)fVar18 * 0x20 + lStack_e8);
                      if (pplVar12 == (longlong **)0x0) {
                        pplVar12 = (longlong **)0x0;
                      }
                      else {
                        *pplVar12 = (longlong *)0x0;
                        lVar5 = (longlong)iStack_1d0;
                        *(int *)(pplVar12 + 1) = iStack_1d0;
                        pplStack_1c8 = pplVar12;
                        if (iStack_1d0 == 0) {
                          *(undefined4 *)((longlong)pplVar12 + 0xc) = 0;
                        }
                        else {
                          FUN_1408132f0(pplVar12,iStack_1d0,0);
                          func_0x0001443f7454(*pplVar12,ppuVar13,lVar5 * 2);
                        }
                        pplVar12[2] = (longlong *)ppuStack_1c0;
                        *(undefined4 *)(pplVar12 + 3) = 0xffffffff;
                      }
                      if (*(int *)(pplVar12 + 1) == 0) {
                        iVar17 = 0;
                        plVar10 = (longlong *)&DAT_1444f7a80;
                      }
                      else {
                        iVar17 = *(int *)(pplVar12 + 1) + -1;
                        plVar10 = *pplVar12;
                      }
                      uVar3 = FUN_140805110(iVar17,plVar10);
                      uStack_1e0 = 0;
                      fStack_1e8 = fVar18;
                      FUN_140e63540(&lStack_e8,auStack_1a0,uVar3,pplVar12);
                    }
                    else {
                      uVar6 = func_0x00014178f2a0(lVar11,&pplStack_190);
                      FUN_14165a020(&lStack_e8,&ppuStack_1d8,uVar6);
                    }
                    uVar3 = func_0x0001417ac4e0(lVar11);
                    fVar18 = fStack_68;
                    if (iStack_64 == 0) {
                      fVar18 = (float)uStack_90;
                      uVar16 = uStack_90 & 0xffffffff;
                      iVar17 = (int)(float)uStack_90 + 1;
                      uStack_90 = CONCAT44(uStack_90._4_4_,iVar17);
                      if (uStack_90._4_4_ < iVar17) {
                        FUN_140863af0(&plStack_98,uVar16);
                      }
                      iVar17 = FUN_140806c80(auStack_88,1);
                      bVar8 = (byte)iVar17 & 0x1f;
                      if (iVar17 < 0) {
                        iVar17 = iVar17 + 0x1f;
                        bVar8 = bVar8 - 0x20;
                      }
                      puVar19 = auStack_88;
                      if (puStack_78 != (undefined1 *)0x0) {
                        puVar19 = puStack_78;
                      }
                      *(uint *)(puVar19 + (longlong)(iVar17 >> 5) * 4) =
                           *(uint *)(puVar19 + (longlong)(iVar17 >> 5) * 4) & ~(1 << (bVar8 & 0x1f))
                      ;
                    }
                    else {
                      fStack_68 = *(float *)((longlong)(int)fStack_68 * 0x20 + 4 +
                                            (longlong)plStack_98);
                      iStack_64 = iStack_64 + -1;
                      if (iStack_64 != 0) {
                        *(undefined4 *)(plStack_98 + (longlong)(int)fStack_68 * 4) = 0xffffffff;
                      }
                    }
                    ppuVar13 = ppuStack_1d8;
                    puVar19 = auStack_88;
                    if (puStack_78 != (undefined1 *)0x0) {
                      puVar19 = puStack_78;
                    }
                    fVar4 = fVar18;
                    if ((int)fVar18 < 0) {
                      fVar4 = (float)((int)fVar18 + 0x1f);
                    }
                    *(uint *)(puVar19 + (longlong)((int)fVar4 >> 5) * 4) =
                         *(uint *)(puVar19 + (longlong)((int)fVar4 >> 5) * 4) |
                         1 << (SUB41(fVar18,0) & 0x1f);
                    pplVar12 = (longlong **)(plStack_98 + (longlong)(int)fVar18 * 4);
                    if (pplVar12 == (longlong **)0x0) {
                      pplVar12 = (longlong **)0x0;
                    }
                    else {
                      *pplVar12 = (longlong *)0x0;
                      lVar11 = (longlong)iStack_1d0;
                      *(int *)(pplVar12 + 1) = iStack_1d0;
                      pplStack_1c8 = pplVar12;
                      if (iStack_1d0 == 0) {
                        *(undefined4 *)((longlong)pplVar12 + 0xc) = 0;
                      }
                      else {
                        FUN_1408132f0(pplVar12,iStack_1d0,0);
                        func_0x0001443f7454(*pplVar12,ppuVar13,lVar11 * 2);
                      }
                      *(undefined4 *)(pplVar12 + 2) = uVar3;
                      *(undefined4 *)(pplVar12 + 3) = 0xffffffff;
                    }
                    if (*(int *)(pplVar12 + 1) == 0) {
                      iVar17 = 0;
                      plVar10 = (longlong *)&DAT_1444f7a80;
                    }
                    else {
                      iVar17 = *(int *)(pplVar12 + 1) + -1;
                      plVar10 = *pplVar12;
                    }
                    uVar3 = FUN_140805110(iVar17,plVar10);
                    uStack_1e0 = 0;
                    fStack_1e8 = fVar18;
                    FUN_140e63540(&plStack_98,auStack_19c,uVar3,pplVar12);
                    plVar10 = plStack_1a8;
                  }
                }
                else {
                  lVar11 = (longlong)iVar20;
                  iVar21 = iVar20 + 1;
                  uStack_1b0 = CONCAT44(uStack_1b0._4_4_,iVar21);
                  if (iVar17 < iVar21) {
                    FUN_140813630(&plStack_1b8,iVar20);
                    iVar21 = (int)uStack_1b0;
                  }
                  iVar20 = iVar21;
                  ppuVar13 = ppuStack_1d8;
                  pplVar12 = (longlong **)(plStack_1b8 + lVar11 * 2);
                  *pplVar12 = (longlong *)0x0;
                  lVar11 = (longlong)iStack_1d0;
                  *(int *)(pplVar12 + 1) = iStack_1d0;
                  pplStack_1c8 = pplVar12;
                  if (iStack_1d0 == 0) {
                    *(undefined4 *)((longlong)pplVar12 + 0xc) = 0;
                  }
                  else {
                    FUN_1408132f0(pplVar12,iStack_1d0,0);
                    func_0x0001443f7454(*pplVar12,ppuVar13,lVar11 * 2);
                  }
                }
                if (ppuStack_1d8 != (undefined8 **)0x0) {
                  FUN_141ca4720();
                }
                iVar17 = uStack_1b0._4_4_;
              }
            }
            plVar7 = plVar7 + 1;
          } while (plVar7 != plVar10);
        }
        plVar7 = plStack_1b8;
        pplStack_190 = (longlong **)&ppuStack_1d8;
        pplStack_1c8 = &plStack_188;
        plStack_1a8 = (longlong *)&puStack_138;
        ppuStack_1d8 = (undefined8 **)0x0;
        iStack_1d0 = iVar20;
        if (iVar20 == 0) {
          uStack_1cc = 0;
        }
        else {
          FUN_140813260(&ppuStack_1d8,iVar20,0);
          ppuVar13 = ppuStack_1d8;
          iVar17 = iVar20;
          do {
            *ppuVar13 = (undefined8 *)0x0;
            iVar21 = (int)plVar7[1];
            lVar11 = *plVar7;
            *(int *)(ppuVar13 + 1) = iVar21;
            if (iVar21 == 0) {
              *(undefined4 *)((longlong)ppuVar13 + 0xc) = 0;
            }
            else {
              ppuStack_1c0 = ppuVar13;
              FUN_1408132f0(ppuVar13,iVar21,0);
              func_0x0001443f7454(*ppuVar13,lVar11);
            }
            ppuVar13 = ppuVar13 + 2;
            plVar7 = plVar7 + 2;
            iVar17 = iVar17 + -1;
          } while (iVar17 != 0);
        }
        ppuStack_1c0 = &plStack_188;
        plStack_188 = (longlong *)0x0;
        uStack_180 = 0;
        uStack_168 = 0;
        uStack_160 = 0x8000000000;
        uStack_158 = 0xffffffff;
        uStack_148 = 0;
        uStack_140 = 0;
        FUN_14165e9b0(&plStack_188,&plStack_98);
        ppuStack_1c0 = &puStack_138;
        puStack_138 = (undefined8 *)0x0;
        uStack_130 = 0;
        uStack_118 = 0;
        uStack_110 = 0x8000000000;
        uStack_108 = 0xffffffff;
        uStack_f8 = 0;
        uStack_f0 = 0;
        FUN_14165ea40(&puStack_138,&lStack_e8);
        plVar7 = (longlong *)FUN_141d52820(&ppuStack_1c0);
        lVar11 = *plVar7;
        lVar5 = *(longlong *)(lStack_198 + 0x170);
        uVar6 = FUN_1414a1d80();
        fStack_1e8 = (float)((double)(lVar11 - lVar5) * 1e-07);
        FUN_1414bea60(uVar6,&puStack_138,&plStack_188,&ppuStack_1d8);
        plVar10 = plStack_1b8;
        plVar7 = plStack_1b8;
        for (; iVar20 != 0; iVar20 = iVar20 + -1) {
          if (*plVar7 != 0) {
            FUN_141ca4720();
          }
          plVar7 = plVar7 + 2;
        }
        if (plVar10 != (longlong *)0x0) {
          FUN_141ca4720(plVar10);
        }
        uStack_50 = 0;
        if (lStack_58 != 0) {
          FUN_141ca4720();
        }
        FUN_14149a9a0(&plStack_98,0);
        if (puStack_78 != (undefined1 *)0x0) {
          FUN_141ca4720();
        }
        if (plStack_98 != (longlong *)0x0) {
          FUN_141ca4720();
        }
        uStack_a0 = uStack_a0 & 0xffffffff00000000;
        if (lStack_a8 != 0) {
          FUN_141ca4720();
        }
        FUN_14149a9a0(&lStack_e8,0);
        if (puStack_c8 != (undefined1 *)0x0) {
          FUN_141ca4720();
        }
        if (lStack_e8 != 0) {
          FUN_141ca4720();
        }
      }
      FUN_1443f1b00(uStack_48 ^ (ulonglong)auStack_208);
      return;
    }
    lVar11 = *plVar10;
    if (lVar11 != 0) {
      uStack_e0 = (undefined1 *)0x141674b15;
      lVar5 = FUN_141aef960();
      if ((*(int *)(lVar5 + 0x38) <= *(int *)(*(longlong *)(lVar11 + 0x10) + 0x38)) &&
         (*(longlong *)
           (*(longlong *)(*(longlong *)(lVar11 + 0x10) + 0x30) +
           (longlong)*(int *)(lVar5 + 0x38) * 8) == lVar5 + 0x30)) {
        iVar20 = *(int *)(lVar11 + 0xc);
        if (iVar20 < _DAT_1461958d4) {
          uVar9 = iVar20 >> 0x1f & 0xffff;
          uVar2 = iVar20 + uVar9;
          lVar5 = *(longlong *)(_DAT_1461958c0 + (longlong)((int)uVar2 >> 0x10) * 8) +
                  (longlong)(int)((uVar2 & 0xffff) - uVar9) * 0x18;
        }
        else {
          lVar5 = 0;
        }
        if ((*(uint *)(lVar5 + 8) >> 0x1d & 1) == 0) {
          if ((*(byte *)(lVar11 + 0x22a) & 8) != 0) {
            *(undefined4 *)(lVar11 + 0x340) = 0xffffffff;
          }
          if (*(char *)(lVar11 + 0x42a) == '\x01') {
            iVar20 = *(int *)(param_1 + 0x308);
            *(int *)(param_1 + 0x308) = iVar20 + 1;
            if (*(int *)(param_1 + 0x30c) < iVar20 + 1) {
              uStack_e0 = &LAB_141674bc9;
              FUN_1408133f0(param_1 + 0x300,iVar20);
            }
            lVar5 = *(longlong *)(param_1 + 0x300);
          }
          else {
            if (*(char *)(lVar11 + 0x42a) != '\x02') goto LAB_141674c0b;
            iVar20 = *(int *)(param_1 + 0x318);
            *(int *)(param_1 + 0x318) = iVar20 + 1;
            if (*(int *)(param_1 + 0x31c) < iVar20 + 1) {
              uStack_e0 = &LAB_141674c00;
              FUN_1408133f0(param_1 + 0x310,iVar20);
            }
            lVar5 = *(longlong *)(param_1 + 0x310);
          }
          *(longlong *)(lVar5 + (longlong)iVar20 * 8) = lVar11;
        }
      }
    }
LAB_141674c0b:
    plVar10 = plVar10 + 1;
  } while( true );
}

