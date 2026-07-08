import React from 'react';
import './Panel.css';

interface PanelProps extends React.HTMLAttributes<HTMLDivElement> {
  title?: string;
}

export const Panel: React.FC<PanelProps> = ({ title, children, className = '', ...props }) => {
  return (
    <div className={`ui-panel ${className}`} {...props}>
      {title && <div className="ui-panel-header">{title}</div>}
      <div className="ui-panel-content">
        {children}
      </div>
    </div>
  );
};
