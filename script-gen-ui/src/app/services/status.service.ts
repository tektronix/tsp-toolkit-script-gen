import { Injectable } from '@angular/core';
import { BehaviorSubject, Observable } from 'rxjs';
import { StatusMsg } from '../model/sweep_data/statusMsg';
import { BannerEntry } from '../model/sweep_data/bannerEntry';

@Injectable({ providedIn: 'root' })
export class StatusService {
  private readonly _status = new BehaviorSubject<BannerEntry[] | undefined>(undefined);
  readonly status$: Observable<BannerEntry[] | undefined> = this._status.asObservable();
  private conditionEntries: BannerEntry[] = [];
  private eventEntries: BannerEntry[] = [];

  add(msg: StatusMsg): BannerEntry {
    const displayed = this.eventEntries.find(
      existing =>
        existing.status.status_type === msg.status_type &&
        existing.status.message === msg.message
    );

    if (displayed) {
      if (displayed.status === msg) {
        return displayed;
      }
      this.eventEntries = this.eventEntries.filter(existing => existing !== displayed);
    }
    const entry = new BannerEntry(msg);
    this.eventEntries = [entry, ...this.eventEntries];
    this.publish();

    const timeout = msg.timeout_ms ?? 5000;
    if (timeout > 0) {
      setTimeout(() => {
        this.remove(entry);
      }, timeout);
    }
    return entry;
  }

  setConditions(statuses: StatusMsg[]): void {
    this.conditionEntries = statuses.map(status => new BannerEntry(status));
    this.publish();
  }

  remove(entry: BannerEntry): void {
    this.eventEntries = this.eventEntries.filter(existing => existing !== entry);
    this.conditionEntries = this.conditionEntries.filter(existing => existing !== entry);
    this.publish();
  }

  clear(): void {
    this.eventEntries = [];
    this.publish();
  }

  private publish(): void {
    const entries = [...this.eventEntries, ...this.conditionEntries];
    this._status.next(entries.length > 0 ? entries : undefined);
  }
}
