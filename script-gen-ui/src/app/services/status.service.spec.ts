import { fakeAsync, tick } from '@angular/core/testing';
import { StatusType } from '../model/interface';
import { StatusMsg } from '../model/sweep_data/statusMsg';
import { StatusService } from './status.service';

function status(message: string, timeout_ms?: number, status_type = StatusType.Error): StatusMsg {
  return new StatusMsg({ status_type, message, time_stamp: 'now', timeout_ms });
}

describe('StatusService', () => {
  let service: StatusService;
  let messages: string[];

  beforeEach(() => {
    service = new StatusService();
    messages = [];
    service.status$.subscribe(entries => {
      messages = (entries ?? []).map(entry => entry.status.message);
    });
  });

  it('replaces active condition banners from each backend snapshot', () => {
    service.setConditions([status('invalid channel one'), status('invalid channel two')]);
    expect(messages).toEqual(['invalid channel one', 'invalid channel two']);

    service.setConditions([status('invalid channel two')]);
    expect(messages).toEqual(['invalid channel two']);

    service.setConditions([]);
    expect(messages).toEqual([]);
  });

  it('clears transient events without clearing active conditions', () => {
    service.setConditions([status('invalid channel', 0)]);
    service.add(status('save failed', 0));

    service.clear();

    expect(messages).toEqual(['invalid channel']);
  });

  it('expires a transient event without removing active conditions', fakeAsync(() => {
    service.setConditions([status('invalid channel', 0)]);
    service.add(status('operation complete', 10, StatusType.Info));

    tick(10);

    expect(messages).toEqual(['invalid channel']);
  }));

  it('gives a new occurrence its own timeout without duplicating the banner', fakeAsync(() => {
    const original = service.add(status('save failed'));
    tick(4500);

    const replacement = service.add(status('save failed'));
    expect(replacement).not.toBe(original);
    expect(messages).toEqual(['save failed']);

    tick(500);
    expect(messages).toEqual(['save failed']);
    tick(4499);
    expect(messages).toEqual(['save failed']);
    tick(1);
    expect(messages).toEqual([]);
  }));

  it('honors a zero timeout on a replacement occurrence', fakeAsync(() => {
    service.add(status('save failed'));
    tick(4500);

    const replacement = service.add(status('save failed', 0));
    tick(60000);
    expect(messages).toEqual(['save failed']);

    service.remove(replacement);
    expect(messages).toEqual([]);
  }));

  it('reuses the same message instance without restarting its timer', fakeAsync(() => {
    const message = status('save failed');
    const original = service.add(message);
    tick(4500);

    expect(service.add(message)).toBe(original);
    expect(messages).toEqual(['save failed']);

    tick(500);
    expect(messages).toEqual([]);
  }));
});
