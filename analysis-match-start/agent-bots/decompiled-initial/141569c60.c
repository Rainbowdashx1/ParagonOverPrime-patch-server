// Entry: 141569c60
// Requested addresses: 141569c60
// Status: ok

void FUN_141569c60(longlong param_1,longlong param_2)

{
  longlong *plVar1;
  int *piVar2;
  uint *puVar3;
  uint uVar4;
  undefined *puVar5;
  double dVar6;
  int iVar7;
  int iVar8;
  int iVar9;
  longlong lVar10;
  longlong lVar11;
  longlong *plVar12;
  longlong *plVar13;
  undefined1 uVar14;
  byte bVar15;
  uint uVar16;
  ulonglong uVar17;
  undefined8 *puVar18;
  undefined *puVar19;
  longlong *plVar20;
  int iVar21;
  ulonglong *puVar22;
  int iVar23;
  uint uVar24;
  uint *puVar25;
  bool bVar26;
  undefined4 auStackX_20 [2];
  undefined4 in_stack_fffffffffffffec8;
  undefined2 uVar27;
  undefined *puStack_128;
  undefined8 uStack_120;
  undefined8 uStack_118;
  undefined8 uStack_110;
  uint uStack_108;
  uint uStack_104;
  int iStack_100;
  undefined4 uStack_fc;
  int iStack_f8;
  undefined4 uStack_f4;
  int *piStack_f0;
  longlong *plStack_e8;
  undefined4 uStack_e0;
  longlong lStack_d8;
  undefined8 uStack_d0;
  undefined8 *puStack_c8;
  int iStack_c0;
  undefined4 uStack_bc;
  undefined8 *puStack_b8;
  undefined8 *puStack_b0;
  int iStack_a8;
  undefined4 uStack_a4;
  longlong *plStack_a0;
  undefined8 uStack_98;
  undefined8 uStack_90;
  uint uStack_88;
  uint uStack_84;
  longlong lStack_80;
  int iStack_78;
  undefined1 auStack_70 [8];
  longlong *plStack_68;
  undefined4 uStack_60;
  uint uStack_5c;
  uint *puStack_58;
  uint uStack_50;
  uint uStack_4c;
  longlong lStack_48;
  
  uVar27 = (undefined2)((uint)in_stack_fffffffffffffec8 >> 0x10);
  auStackX_20[0] = 0;
  puStack_128 = (undefined *)0x0;
  uStack_120 = 0;
  FUN_140813ba0(&puStack_128,0x11);
  iVar21 = (int)uStack_120 + 0x11;
  uStack_120 = CONCAT44(uStack_120._4_4_,iVar21);
  if (uStack_120._4_4_ < iVar21) {
    FUN_1408136b0(&puStack_128);
    iVar21 = (int)uStack_120;
  }
  puVar5 = puStack_128;
  iVar23 = CONCAT22(uVar27,0x3f);
  FUN_1408b88b0(puStack_128,0x11,&UNK_144b81198,0x11,iVar23);
  plVar12 = *(longlong **)(param_2 + 0x28);
  if ((int)plVar12[1] != *(int *)((longlong)plVar12 + 0x34)) {
    if (iVar21 == 0) {
      puVar19 = &DAT_1444f7a80;
      iVar7 = 0;
    }
    else {
      iVar7 = iVar21 + -1;
      puVar19 = puVar5;
    }
    iVar7 = FUN_140805110(iVar7,puVar19);
    plVar13 = plVar12 + 7;
    if ((longlong *)plVar12[8] != (longlong *)0x0) {
      plVar13 = (longlong *)plVar12[8];
    }
    iVar7 = *(int *)((longlong)plVar13 + ((longlong)(int)plVar12[9] - 1U & (longlong)iVar7) * 4);
    if (iVar7 != -1) {
      lVar11 = *plVar12;
      do {
        lVar10 = (longlong)iVar7;
        iVar9 = *(int *)(lVar11 + 8 + lVar10 * 0x28);
        if (iVar9 == iVar21) {
          if (1 < iVar9) {
            iVar9 = func_0x000141c73aa0(*(undefined8 *)(lVar11 + lVar10 * 0x28),puVar5);
            bVar26 = iVar9 == 0;
            goto LAB_141569d7d;
          }
LAB_141569fc2:
          if (iVar7 != -1) {
            lVar11 = *plVar12 + lVar10 * 0x28;
            plVar12 = (longlong *)(lVar11 + 0x10);
            if (lVar11 == 0) {
              plVar12 = (longlong *)0x0;
            }
            if ((plVar12 != (longlong *)0x0) && (*plVar12 != 0)) {
              bVar26 = true;
              goto LAB_141569d98;
            }
          }
          break;
        }
        bVar26 = iVar9 + iVar21 == 1;
LAB_141569d7d:
        if (bVar26) goto LAB_141569fc2;
        lVar11 = *plVar12;
        iVar7 = *(int *)(lVar11 + 0x20 + lVar10 * 0x28);
      } while (iVar7 != -1);
    }
  }
  bVar26 = false;
LAB_141569d98:
  iVar21 = 0;
  if (puVar5 != (undefined *)0x0) {
    FUN_141ca4720(puVar5);
  }
  if (bVar26) {
    plVar12 = (longlong *)(param_1 + 0x28);
    FUN_14155eb60(plVar12);
    *(undefined4 *)(param_1 + 0x30) = 0;
    if (*(int *)(param_1 + 0x34) != 0) {
      FUN_1409037a0(plVar12,0);
    }
    *(undefined4 *)(param_1 + 0x58) = 0xffffffff;
    *(undefined4 *)(param_1 + 0x5c) = 0;
    *(undefined4 *)(param_1 + 0x50) = 0;
    if (0x80 < *(uint *)(param_1 + 0x54)) {
      *(undefined4 *)(param_1 + 0x54) = 0x80;
      FUN_140812ac0(param_1 + 0x38,0);
    }
    lVar11 = func_0x0001414a7540(param_1);
    plVar13 = (longlong *)(lVar11 + 0x1848);
    uStack_118 = (undefined *)0x100000000;
    puVar3 = (uint *)(lVar11 + 0x1858);
    uStack_104 = 0;
    iStack_100 = 0;
    uVar4 = *(uint *)(lVar11 + 0x1870);
    if (uVar4 != 0) {
      puVar25 = puVar3;
      if (*(uint **)(lVar11 + 0x1868) != (uint *)0x0) {
        puVar25 = *(uint **)(lVar11 + 0x1868);
      }
      uVar16 = *puVar25;
      while (uVar16 == 0) {
        iVar21 = iVar21 + 1;
        uVar17 = (ulonglong)uStack_118 >> 0x20;
        uStack_118 = (undefined *)CONCAT44((int)uVar17,iVar21);
        iStack_100 = iStack_100 + 0x20;
        if ((int)(((int)(uVar4 - 1) >> 0x1f & 0x1fU) + (uVar4 - 1)) >> 5 < iVar21)
        goto LAB_141569ebc;
        uVar16 = puVar25[iVar21];
      }
      uVar16 = uVar16 - 1 & uVar16 ^ uVar16;
      uStack_118 = (undefined *)CONCAT44(uVar16,SUB84(uStack_118,0));
      uVar17 = (ulonglong)uVar16 * 2 | 1;
      lVar10 = 0x3f;
      if (uVar17 != 0) {
        for (; uVar17 >> lVar10 == 0; lVar10 = lVar10 + -1) {
        }
      }
      uStack_104 = iStack_100 + -1 + (int)lVar10;
      if ((int)uVar4 < (int)uStack_104) {
LAB_141569ebc:
        uStack_104 = uVar4;
      }
    }
    uStack_98 = uStack_118;
    puVar5 = uStack_98;
    uStack_50 = 0xffffffff;
    uStack_4c = uStack_104;
    lStack_80 = CONCAT44(uStack_fc,iStack_100);
    uStack_98._0_4_ = SUB84(uStack_118,0);
    uStack_98._4_4_ = (uint)((ulonglong)uStack_118 >> 0x20);
    uStack_60 = (undefined4)uStack_98;
    uStack_5c = uStack_98._4_4_;
    uStack_104 = *(uint *)(lVar11 + 0x1870);
    iVar21 = (int)uStack_104 >> 5;
    uStack_108 = -1 << ((byte)uStack_104 & 0x1f);
    uVar24 = uStack_104 & 0xffffffe0;
    uStack_110 = puVar3;
    plStack_a0 = plVar13;
    uStack_98 = puVar5;
    uStack_90 = puVar3;
    puStack_58 = puVar3;
    lStack_48 = lStack_80;
    uStack_88 = uStack_50;
    uStack_84 = uStack_4c;
    plStack_68 = plVar13;
    uVar16 = uStack_104;
    if (uStack_104 != uVar4) {
      puVar25 = puVar3;
      if (*(uint **)(lVar11 + 0x1868) != (uint *)0x0) {
        puVar25 = *(uint **)(lVar11 + 0x1868);
      }
      uVar16 = puVar25[iVar21] & uStack_108;
      while (uVar16 == 0) {
        iVar21 = iVar21 + 1;
        uVar24 = uVar24 + 0x20;
        if ((int)(((int)(uVar4 - 1) >> 0x1f & 0x1fU) + (uVar4 - 1)) >> 5 < iVar21)
        goto LAB_141569f92;
        uVar16 = puVar25[iVar21];
        uStack_108 = 0xffffffff;
      }
      uVar17 = (ulonglong)(uVar16 - 1 & uVar16 ^ uVar16) * 2 | 1;
      lVar11 = 0x3f;
      if (uVar17 != 0) {
        for (; uVar17 >> lVar11 == 0; lVar11 = lVar11 + -1) {
        }
      }
      uStack_104 = (uVar24 - 1) + (int)lVar11;
      uVar16 = uStack_104;
      if ((int)uVar4 < (int)uStack_104) {
LAB_141569f92:
        uStack_104 = uVar4;
        uVar16 = uVar4;
      }
    }
    while( true ) {
      uVar27 = (undefined2)((uint)iVar23 >> 0x10);
      if (((uStack_4c == uVar16) && (puStack_58 == puVar3)) && (plStack_68 == plVar13)) {
        bVar26 = false;
      }
      else {
        bVar26 = true;
      }
      if (!bVar26) break;
      plVar20 = (longlong *)((longlong)(int)uStack_4c * 0x38 + *plStack_68);
      plStack_a0 = (longlong *)*plVar20;
      FUN_14151e8b0(&uStack_98,plVar20 + 1);
      lVar11 = lStack_80;
      uStack_118 = &UNK_144b787d0;
      uStack_110 = (uint *)CONCAT71(uStack_110._1_7_,(undefined1)uStack_90);
      uStack_110 = (uint *)CONCAT44(uStack_90._4_4_,(undefined4)uStack_110);
      uStack_108 = uStack_88;
      piStack_f0 = &iStack_100;
      iStack_100 = 0;
      uStack_fc = 0;
      lVar10 = (longlong)iStack_78;
      iStack_f8 = iStack_78;
      if (iStack_78 == 0) {
        uStack_f4 = 0;
        uVar14 = (undefined1)uStack_90;
      }
      else {
        FUN_1408132f0(&iStack_100,iStack_78,0);
        func_0x0001443f7454(CONCAT44(uStack_fc,iStack_100),lVar11,lVar10 * 2);
        uVar14 = (undefined1)uStack_110;
      }
      plVar20 = plStack_a0;
      plStack_e8 = plStack_a0;
      uStack_e0._0_2_ = CONCAT11(1,uVar14);
      if (*(int *)(param_1 + 0x5c) == 0) {
        iVar23 = *(int *)(param_1 + 0x30);
        *(int *)(param_1 + 0x30) = iVar23 + 1;
        if (*(int *)(param_1 + 0x34) < iVar23 + 1) {
          FUN_140863a50(plVar12,iVar23);
        }
        iVar21 = FUN_140806c80(param_1 + 0x38,1);
        bVar15 = (byte)iVar21 & 0x1f;
        if (iVar21 < 0) {
          iVar21 = iVar21 + 0x1f;
          bVar15 = bVar15 - 0x20;
        }
        lVar11 = param_1 + 0x38;
        if (*(longlong *)(param_1 + 0x48) != 0) {
          lVar11 = *(longlong *)(param_1 + 0x48);
        }
        puVar25 = (uint *)(lVar11 + (longlong)(iVar21 >> 5) * 4);
        *puVar25 = *puVar25 & ~(1 << (bVar15 & 0x1f));
      }
      else {
        iVar23 = *(int *)(param_1 + 0x58);
        iVar7 = *(int *)((longlong)iVar23 * 0x1c + 4 + *plVar12);
        *(int *)(param_1 + 0x58) = iVar7;
        iVar21 = *(int *)(param_1 + 0x5c) + -1;
        *(int *)(param_1 + 0x5c) = iVar21;
        if (iVar21 != 0) {
          *(undefined4 *)((longlong)iVar7 * 0x1c + *plVar12) = 0xffffffff;
        }
      }
      lVar11 = param_1 + 0x38;
      if (*(longlong *)(param_1 + 0x48) != 0) {
        lVar11 = *(longlong *)(param_1 + 0x48);
      }
      iVar21 = iVar23;
      if (iVar23 < 0) {
        iVar21 = iVar23 + 0x1f;
      }
      puVar25 = (uint *)(lVar11 + (longlong)(iVar21 >> 5) * 4);
      *puVar25 = *puVar25 | 1 << ((byte)iVar23 & 0x1f);
      puVar22 = (ulonglong *)((longlong)iVar23 * 0x1c + *plVar12);
      if (puVar22 == (ulonglong *)0x0) {
        puVar22 = (ulonglong *)0x0;
      }
      else {
        *puVar22 = (ulonglong)plVar20;
        puVar22[1] = (ulonglong)plStack_e8;
        *(undefined4 *)(puVar22 + 2) = uStack_e0;
        *(undefined4 *)((longlong)puVar22 + 0x14) = 0xffffffff;
      }
      uVar17 = *puVar22;
      iVar21 = func_0x000141d85800(uVar17 & 0xffffffff);
      FUN_14152b030(plVar12,auStackX_20,(int)(uVar17 >> 0x20) + iVar21,puVar22,iVar23,0);
      if (CONCAT44(uStack_fc,iStack_100) != 0) {
        FUN_141ca4720();
      }
      if (lStack_80 != 0) {
        FUN_141ca4720();
      }
      uStack_50 = uStack_50 & ~uStack_5c;
      FUN_14080a650(&uStack_60);
    }
    puStack_128 = (undefined *)0x0;
    uStack_120 = 0;
    FUN_140813ba0(&puStack_128,0x11);
    iVar21 = (int)uStack_120 + 0x11;
    uStack_120 = CONCAT44(uStack_120._4_4_,iVar21);
    if (uStack_120._4_4_ < iVar21) {
      FUN_1408136b0(&puStack_128);
    }
    FUN_1408b88b0(puStack_128,0x11,&UNK_144b81198,0x11,CONCAT22(uVar27,0x3f));
    plVar13 = (longlong *)FUN_141d9d020(*(undefined8 *)(param_2 + 0x28),&puStack_128);
    puStack_c8 = (undefined8 *)0x0;
    iVar21 = (int)plVar13[1];
    lVar11 = *plVar13;
    iStack_c0 = iVar21;
    if (iVar21 == 0) {
      uStack_bc = 0;
    }
    else {
      FUN_140813260(&puStack_c8,iVar21,0);
      puVar18 = puStack_c8;
      do {
        *puVar18 = *(undefined8 *)((lVar11 - (longlong)puStack_c8) + (longlong)puVar18);
        lVar10 = *(longlong *)((lVar11 - (longlong)puStack_c8) + 8 + (longlong)puVar18);
        puVar18[1] = lVar10;
        if (lVar10 != 0) {
          *(int *)(lVar10 + 8) = *(int *)(lVar10 + 8) + 1;
        }
        puVar18 = puVar18 + 2;
        iVar21 = iVar21 + -1;
      } while (iVar21 != 0);
    }
    iVar21 = iStack_c0;
    puVar18 = puStack_c8;
    if (puStack_128 != (undefined *)0x0) {
      FUN_141ca4720();
    }
    piStack_f0 = (int *)(puVar18 + (longlong)iVar21 * 2);
    puStack_b8 = puVar18;
    if ((int *)puVar18 != piStack_f0) {
      do {
        iVar23 = 0;
        uStack_118 = (undefined *)*puStack_b8;
        puVar3 = (uint *)puStack_b8[1];
        if (puVar3 != (uint *)0x0) {
          puVar3[2] = puVar3[2] + 1;
        }
        uStack_110 = puVar3;
        plVar13 = (longlong *)FUN_141d9cc10();
        puStack_b0 = (undefined8 *)0x0;
        iVar7 = (int)plVar13[1];
        lVar11 = *plVar13;
        iStack_a8 = iVar7;
        if (iVar7 == 0) {
          uStack_a4 = 0;
        }
        else {
          FUN_140813260(&puStack_b0,iVar7,0);
          puVar18 = puStack_b0;
          do {
            *puVar18 = *(undefined8 *)((lVar11 - (longlong)puStack_b0) + (longlong)puVar18);
            lVar10 = *(longlong *)((lVar11 - (longlong)puStack_b0) + 8 + (longlong)puVar18);
            puVar18[1] = lVar10;
            if (lVar10 != 0) {
              *(int *)(lVar10 + 8) = *(int *)(lVar10 + 8) + 1;
            }
            puVar18 = puVar18 + 2;
            iVar7 = iVar7 + -1;
          } while (iVar7 != 0);
        }
        iVar7 = iStack_a8;
        puVar18 = puStack_b0;
        if (iStack_a8 < 3) {
          if (iStack_a8 != 0) {
            plVar13 = puStack_b0 + 1;
            iVar23 = iStack_a8;
            do {
              plVar20 = (longlong *)*plVar13;
              if (plVar20 != (longlong *)0x0) {
                plVar1 = plVar20 + 1;
                *(int *)plVar1 = (int)*plVar1 + -1;
                if ((int)*plVar1 == 0) {
                  (**(code **)*plVar20)(plVar20);
                  piVar2 = (int *)((longlong)plVar20 + 0xc);
                  *piVar2 = *piVar2 + -1;
                  if (*piVar2 == 0) {
                    (**(code **)(*plVar20 + 8))(plVar20,1);
                  }
                }
              }
              plVar13 = plVar13 + 2;
              iVar23 = iVar23 + -1;
            } while (iVar23 != 0);
          }
          if (puVar18 != (undefined8 *)0x0) {
            FUN_141ca4720(puVar18);
          }
          if (puVar3 != (uint *)0x0) {
            puVar25 = puVar3 + 2;
            *puVar25 = *puVar25 - 1;
            if (*puVar25 == 0) {
              (*(code *)**(undefined8 **)puVar3)(puVar3);
              puVar25 = puVar3 + 3;
              *puVar25 = *puVar25 - 1;
              if (*puVar25 == 0) {
                (**(code **)(*(longlong *)puVar3 + 8))(puVar3,1);
              }
            }
          }
        }
        else {
          dVar6 = (double)FUN_141d9cd80(*puStack_b0);
          lStack_d8 = 0;
          uStack_d0 = 0;
          auStackX_20[0] = 1;
          FUN_141c42ea0(&lStack_d8,(int)dVar6);
          if ((int)uStack_d0 != 0) {
            iVar23 = (int)uStack_d0 + -1;
          }
          puVar22 = (ulonglong *)FUN_141d7dee0(&plStack_e8,iVar23,lStack_d8,1);
          puVar5 = (undefined *)*puVar22;
          if (lStack_d8 != 0) {
            FUN_141ca4720();
          }
          puStack_128 = puVar5;
          dVar6 = (double)FUN_141d9cd80(puVar18[2]);
          uStack_120 = CONCAT71(uStack_120._1_7_,(char)(int)dVar6);
          dVar6 = (double)FUN_141d9cd80(puVar18[4]);
          uStack_120._0_2_ = CONCAT11((char)(int)dVar6,(undefined1)uStack_120);
          if (*(int *)(param_1 + 0x5c) == 0) {
            iVar23 = *(int *)(param_1 + 0x30);
            *(int *)(param_1 + 0x30) = iVar23 + 1;
            if (*(int *)(param_1 + 0x34) < iVar23 + 1) {
              FUN_140863a50(plVar12,iVar23);
            }
            iVar9 = FUN_140806c80(param_1 + 0x38,1);
            bVar15 = (byte)iVar9 & 0x1f;
            if (iVar9 < 0) {
              iVar9 = iVar9 + 0x1f;
              bVar15 = bVar15 - 0x20;
            }
            lVar11 = param_1 + 0x38;
            if (*(longlong *)(param_1 + 0x48) != 0) {
              lVar11 = *(longlong *)(param_1 + 0x48);
            }
            puVar25 = (uint *)(lVar11 + (longlong)(iVar9 >> 5) * 4);
            *puVar25 = *puVar25 & ~(1 << (bVar15 & 0x1f));
          }
          else {
            iVar23 = *(int *)(param_1 + 0x58);
            iVar9 = *(int *)((longlong)iVar23 * 0x1c + 4 + *plVar12);
            *(int *)(param_1 + 0x58) = iVar9;
            iVar8 = *(int *)(param_1 + 0x5c) + -1;
            *(int *)(param_1 + 0x5c) = iVar8;
            if (iVar8 != 0) {
              *(undefined4 *)((longlong)iVar9 * 0x1c + *plVar12) = 0xffffffff;
            }
          }
          lVar11 = param_1 + 0x38;
          if (*(longlong *)(param_1 + 0x48) != 0) {
            lVar11 = *(longlong *)(param_1 + 0x48);
          }
          iVar9 = iVar23;
          if (iVar23 < 0) {
            iVar9 = iVar23 + 0x1f;
          }
          puVar25 = (uint *)(lVar11 + (longlong)(iVar9 >> 5) * 4);
          *puVar25 = *puVar25 | 1 << ((byte)iVar23 & 0x1f);
          puVar22 = (ulonglong *)((longlong)iVar23 * 0x1c + *plVar12);
          if (puVar22 == (ulonglong *)0x0) {
            puVar22 = (ulonglong *)0x0;
          }
          else {
            *puVar22 = (ulonglong)puVar5;
            puVar22[1] = (ulonglong)puStack_128;
            *(int *)(puVar22 + 2) = (int)uStack_120;
            *(undefined4 *)((longlong)puVar22 + 0x14) = 0xffffffff;
          }
          uVar17 = *puVar22;
          iVar9 = func_0x000141d85800(uVar17 & 0xffffffff);
          FUN_14152b030(plVar12,auStack_70,(int)(uVar17 >> 0x20) + iVar9,puVar22,iVar23,0);
          if (iVar7 != 0) {
            plVar13 = puVar18 + 1;
            do {
              plVar20 = (longlong *)*plVar13;
              if (plVar20 != (longlong *)0x0) {
                plVar1 = plVar20 + 1;
                *(int *)plVar1 = (int)*plVar1 + -1;
                if ((int)*plVar1 == 0) {
                  (**(code **)*plVar20)(plVar20);
                  piVar2 = (int *)((longlong)plVar20 + 0xc);
                  *piVar2 = *piVar2 + -1;
                  if (*piVar2 == 0) {
                    (**(code **)(*plVar20 + 8))(plVar20,1);
                  }
                }
              }
              plVar13 = plVar13 + 2;
              iVar7 = iVar7 + -1;
            } while (iVar7 != 0);
          }
          FUN_141ca4720(puVar18);
          if (puVar3 != (uint *)0x0) {
            puVar25 = puVar3 + 2;
            *puVar25 = *puVar25 - 1;
            if (*puVar25 == 0) {
              (*(code *)**(undefined8 **)puVar3)(puVar3);
              puVar25 = puVar3 + 3;
              *puVar25 = *puVar25 - 1;
              if (*puVar25 == 0) {
                (**(code **)(*(longlong *)puVar3 + 8))(puVar3,1);
              }
            }
          }
        }
        puStack_b8 = puStack_b8 + 2;
      } while ((int *)puStack_b8 != piStack_f0);
      puVar18 = puStack_c8;
    }
    if (iVar21 != 0) {
      plVar12 = puVar18 + 1;
      do {
        plVar13 = (longlong *)*plVar12;
        if (plVar13 != (longlong *)0x0) {
          plVar20 = plVar13 + 1;
          *(int *)plVar20 = (int)*plVar20 + -1;
          if ((int)*plVar20 == 0) {
            (**(code **)*plVar13)(plVar13);
            piVar2 = (int *)((longlong)plVar13 + 0xc);
            *piVar2 = *piVar2 + -1;
            if (*piVar2 == 0) {
              (**(code **)(*plVar13 + 8))(plVar13,1);
            }
          }
        }
        plVar12 = plVar12 + 2;
        iVar21 = iVar21 + -1;
      } while (iVar21 != 0);
    }
    if (puVar18 != (undefined8 *)0x0) {
      FUN_141ca4720(puVar18);
    }
  }
  return;
}


